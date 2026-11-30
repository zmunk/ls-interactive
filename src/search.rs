use std::{
    ops::Range,
    path::{Path, PathBuf},
};

use ratatui::{
    style::Style,
    text::{Line, Span},
};

use super::{config::SearchStyles, row_text, Row};

#[derive(PartialEq, Eq)]
pub(super) enum Phase {
    Query,
    Navigate,
}

pub(super) struct Search {
    pub(super) phase: Phase,
    pub(super) query: String,
    original: Option<PathBuf>,
    original_row: Option<usize>,
    matches: Vec<(usize, Vec<Range<usize>>)>,
}

impl Search {
    pub(super) fn new(rows: &[Row], selected: Option<usize>) -> Self {
        let original = selected.and_then(|index| rows[index].entry.clone());
        Self {
            phase: Phase::Query,
            query: String::new(),
            original_row: selected.filter(|_| original.is_none()),
            original,
            matches: Vec::new(),
        }
    }

    pub(super) fn update(&mut self, rows: &[Row]) {
        self.matches.clear();
        if self.query.is_empty() {
            return;
        }
        let query = lowercase(&self.query);
        self.matches
            .extend(rows.iter().enumerate().filter_map(|(index, row)| {
                let name = row.name.as_ref()?;
                let text = row_text(&row.line);
                let ranges = match_ranges(&text[name.clone()], name.start, &query);
                (!ranges.is_empty()).then_some((index, ranges))
            }));
    }

    pub(super) fn count(&self) -> usize {
        self.matches.len()
    }

    pub(super) fn query_offset(&self, offset: usize, height: usize) -> usize {
        self.matches
            .first()
            .map_or(0, |(first, _)| offset.max(first.saturating_sub(height / 2)))
    }

    /// Keeps the preferred entry even when it does not match, so refreshes do not
    /// pull the cursor away from a row the user moved to deliberately.
    pub(super) fn selection(&self, rows: &[Row], preferred: Option<&Path>) -> Option<usize> {
        preferred
            .and_then(|path| {
                rows.iter()
                    .position(|row| row.entry.as_deref() == Some(path))
            })
            .or_else(|| self.matches.first().map(|(index, _)| *index))
    }

    pub(super) fn restore(&self, rows: &[Row]) -> Option<usize> {
        self.original
            .as_ref()
            .and_then(|path| rows.iter().position(|row| row.entry.as_ref() == Some(path)))
            .or_else(|| self.original_row.filter(|&index| index < rows.len()))
            .or_else(|| (!rows.is_empty()).then_some(0))
    }

    /// Nearest match strictly after (or before) `selected`, which need not match.
    pub(super) fn step(&self, selected: usize, forward: bool) -> Option<usize> {
        let next = if forward {
            self.matches
                .partition_point(|(index, _)| *index <= selected)
        } else {
            self.matches
                .partition_point(|(index, _)| *index < selected)
                .checked_sub(1)?
        };
        self.matches.get(next).map(|(index, _)| *index)
    }

    fn position(&self, row: usize) -> Option<usize> {
        self.matches
            .binary_search_by_key(&row, |(index, _)| *index)
            .ok()
    }

    pub(super) fn render_line(
        &self,
        index: usize,
        line: &Line<'static>,
        selected: bool,
        styles: &SearchStyles,
    ) -> Line<'static> {
        let Some(position) = self.position(index) else {
            return line.clone();
        };
        let style = if selected && self.phase == Phase::Navigate {
            styles.current_match
        } else {
            styles.matches
        };
        highlight(line, &self.matches[position].1, style)
    }
}

fn lowercase(text: &str) -> String {
    text.chars().flat_map(char::to_lowercase).collect()
}

fn match_ranges(name: &str, offset: usize, query: &str) -> Vec<Range<usize>> {
    // Keep the original byte boundaries even when lowercasing expands a character.
    let mut folded = String::new();
    let mut boundaries = Vec::new();
    for (original, ch) in name.char_indices() {
        boundaries.push((folded.len(), original));
        folded.extend(ch.to_lowercase());
    }
    boundaries.push((folded.len(), name.len()));

    let mut ranges: Vec<Range<usize>> = Vec::new();
    for (start, _) in folded.char_indices() {
        if !folded[start..].starts_with(query) {
            continue;
        }
        let original_start = boundaries[boundaries.partition_point(|&(at, _)| at <= start) - 1].1;
        let original_end =
            boundaries[boundaries.partition_point(|&(at, _)| at < start + query.len())].1;
        let range = offset + original_start..offset + original_end;
        if let Some(last) = ranges.last_mut().filter(|last| last.end >= range.start) {
            last.end = last.end.max(range.end);
        } else {
            ranges.push(range);
        }
    }
    ranges
}

fn highlight(line: &Line<'static>, ranges: &[Range<usize>], style: Style) -> Line<'static> {
    let mut line = line.clone();
    let mut offset = 0;
    let mut ranges = ranges.iter().peekable();
    for span in std::mem::take(&mut line.spans) {
        let span_end = offset + span.content.len();
        let mut cursor = offset;
        while let Some(range) = ranges.peek().filter(|range| range.start < span_end) {
            let start = range.start.max(offset);
            let end = range.end.min(span_end);
            if cursor < start {
                line.spans.push(Span::styled(
                    span.content[cursor - offset..start - offset].to_owned(),
                    span.style,
                ));
            }
            if start < end {
                line.spans.push(Span::styled(
                    span.content[start - offset..end - offset].to_owned(),
                    span.style.patch(style),
                ));
            }
            cursor = end;
            if range.end > span_end {
                break;
            }
            ranges.next();
        }
        if cursor == offset {
            line.spans.push(span);
        } else if cursor < span_end {
            line.spans.push(Span::styled(
                span.content[cursor - offset..].to_owned(),
                span.style,
            ));
        }
        offset = span_end;
    }
    line
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::style::{Color, Modifier};

    fn row(name: &str) -> Row {
        Row {
            line: Line::raw(format!("meta '{name}'/")),
            name: Some(6..6 + name.len()),
            entry: Some(PathBuf::from(name)),
        }
    }

    #[test]
    fn navigates_matching_rows_without_wrapping_and_preserves_entry_on_refresh() {
        let mut rows = [row("Alpha"), row("meta"), row("ALPHA-alpha")];
        let mut search = Search::new(&rows, Some(1));
        search.query = "alpha".into();
        search.update(&rows);
        assert_eq!(search.count(), 2);
        assert_eq!(search.selection(&rows, None), Some(0));
        assert_eq!(search.step(0, false), None);
        assert_eq!(search.step(0, true), Some(2));
        assert_eq!(search.step(2, false), Some(0));
        assert_eq!(search.step(2, true), None);
        assert_eq!(search.step(1, true), Some(2));
        assert_eq!(search.step(1, false), Some(0));
        let preferred = rows[0].entry.clone();
        rows.rotate_left(1);
        search.update(&rows);
        assert_eq!(search.selection(&rows, preferred.as_deref()), Some(2));
        assert_eq!(search.selection(&rows, rows[0].entry.as_deref()), Some(0));
        search.update(&rows[..2]);
        assert_eq!(search.selection(&rows[..2], preferred.as_deref()), Some(1));
        assert_eq!(search.restore(&rows), Some(0));
    }

    #[test]
    fn centers_lower_query_matches_and_scrolls_to_top_without_matches() {
        let rows: Vec<_> = (0..9).map(|number| row(&format!("file{number}"))).collect();
        let mut search = Search::new(&rows, Some(2));
        search.query = "8".into();
        search.update(&rows);
        assert_eq!(search.query_offset(0, 5), 6);
        assert_eq!(search.query_offset(6, 5), 6);
        assert_eq!(search.query_offset(7, 5), 7);

        search.query = "missing".into();
        search.update(&rows);
        assert_eq!(search.query_offset(7, 5), 0);
    }

    #[test]
    fn ignores_metadata_and_handles_empty_queries_and_no_matches() {
        let rows = [row("file")];
        let mut search = Search::new(&rows, None);
        for query in ["", "meta", "/"] {
            search.query = query.into();
            search.update(&rows);
            assert_eq!(search.count(), 0);
            assert_eq!(search.selection(&rows, None), None);
        }
    }

    #[test]
    fn highlights_repeated_and_overlapping_matches_with_original_byte_offsets() {
        assert_eq!(match_ranges("İxİ", 4, "i"), vec![4..6, 7..9]);
        assert_eq!(match_ranges("aAaA", 0, "aaa"), vec![0..4]);
    }

    #[test]
    fn highlights_across_spans_and_only_emphasizes_the_selected_navigate_match() {
        let base = Style::default().fg(Color::Blue);
        let mut row = row("File");
        row.line = Line::from(vec![Span::styled("meta 'Fi", base), Span::raw("le'/")]);
        let mut search = Search::new(std::slice::from_ref(&row), None);
        search.query = "file".into();
        search.update(std::slice::from_ref(&row));
        let mut styles = SearchStyles::default();
        let accent = Some(Color::Rgb(0xE8, 0x79, 0xF9));
        let query = search.render_line(0, &row.line, true, &styles);
        assert_eq!(row_text(&query), row_text(&row.line));
        assert_eq!(query.spans[0].style, base);
        assert_eq!(query.spans[1].style.bg, None);
        assert_eq!(query.spans[2].style.fg, accent);
        assert!(query.spans[2].style.add_modifier.contains(Modifier::BOLD));
        assert!(!query.spans[2]
            .style
            .add_modifier
            .contains(Modifier::UNDERLINED));
        search.phase = Phase::Navigate;
        let active = search.render_line(0, &row.line, true, &styles);
        assert_eq!(active.spans[1].style.bg, accent);
        assert_eq!(active.spans[2].style.bg, accent);
        assert_eq!(search.render_line(0, &row.line, false, &styles), query);

        styles.matches = styles.matches.fg(Color::Cyan);
        styles.current_match = styles.current_match.bg(Color::Green);
        let ordinary = search.render_line(0, &row.line, false, &styles);
        let active = search.render_line(0, &row.line, true, &styles);
        assert_eq!(ordinary.spans[2].style.fg, Some(Color::Cyan));
        assert_eq!(active.spans[2].style.bg, Some(Color::Green));
    }
}
