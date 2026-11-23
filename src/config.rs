use std::{env, fs, io, path::PathBuf};

use ratatui::style::{Color, Modifier, Style};
use toml::{Table, Value};

pub(super) struct Config {
    pub(super) jump_hint_style: Style,
    pub(super) search: SearchStyles,
}

pub(super) struct SearchStyles {
    pub(super) matches: Style,
    pub(super) current_match: Style,
}

impl Default for SearchStyles {
    fn default() -> Self {
        let accent = Color::Rgb(0xE8, 0x79, 0xF9);
        Self {
            matches: Style::default().fg(accent).add_modifier(Modifier::BOLD),
            current_match: Style::default()
                .fg(Color::Black)
                .bg(accent)
                .add_modifier(Modifier::BOLD),
        }
    }
}

impl Default for Config {
    fn default() -> Self {
        Self {
            jump_hint_style: Style::default()
                .fg(Color::Rgb(0xFF, 0xB4, 0x54))
                .bg(Color::Reset)
                .add_modifier(Modifier::BOLD),
            search: SearchStyles::default(),
        }
    }
}

impl Config {
    pub(super) fn load() -> io::Result<Self> {
        let Some(home) = env::var_os("HOME").filter(|home| !home.is_empty()) else {
            return Ok(Self::default());
        };
        let path = PathBuf::from(home).join(".config/ls-interactive/config.toml");
        let result = match fs::read_to_string(&path) {
            Ok(text) => Self::parse(&text),
            Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(Self::default()),
            Err(err) => Err(err),
        };
        result.map_err(|err| io::Error::new(err.kind(), format!("{}: {err}", path.display())))
    }

    fn parse(text: &str) -> io::Result<Self> {
        let table: Table = text.parse().map_err(invalid_data)?;
        let mut config = Self::default();
        apply_colors(&table, "jump_hints", &mut config.jump_hint_style)?;
        apply_colors(&table, "search_matches", &mut config.search.matches)?;
        apply_colors(
            &table,
            "search_current_match",
            &mut config.search.current_match,
        )?;
        Ok(config)
    }
}

fn invalid_data(message: impl std::fmt::Display) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message.to_string())
}

fn apply_colors(table: &Table, name: &str, style: &mut Style) -> io::Result<()> {
    let Some(section) = table.get(name) else {
        return Ok(());
    };
    let section = section
        .as_table()
        .ok_or_else(|| invalid_data(format!("{name} must be a table")))?;
    if let Some(value) = section.get("fg") {
        *style = style.fg(parse_color(name, "fg", value)?);
    }
    if let Some(value) = section.get("bg") {
        *style = style.bg(parse_color(name, "bg", value)?);
    }
    Ok(())
}

fn parse_color(section: &str, key: &str, value: &Value) -> io::Result<Color> {
    value
        .as_str()
        .filter(|value| value.is_ascii())
        .and_then(|value| value.parse().ok())
        .ok_or_else(|| {
            invalid_data(format!(
                "{section}.{key} must be a color string (e.g. \"red\" or \"#ff0000\")"
            ))
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_and_independent_color_overrides() {
        let defaults = Config::parse("").unwrap().jump_hint_style;
        assert_eq!(defaults.fg, Some(Color::Rgb(0xFF, 0xB4, 0x54)));
        assert_eq!(defaults.bg, Some(Color::Reset));
        let custom = Config::parse("[jump_hints]\nfg = 'red'\n")
            .unwrap()
            .jump_hint_style;
        assert_eq!(custom, defaults.fg(Color::Red));
        let custom = Config::parse("[jump_hints]\nbg = '#102030'\n")
            .unwrap()
            .jump_hint_style;
        assert_eq!(custom, defaults.bg(Color::Rgb(16, 32, 48)));
    }

    #[test]
    fn configures_search_match_colors_independently() {
        let defaults = SearchStyles::default();
        let styles = Config::parse(
            "[search_matches]\nfg = 'cyan'\n[search_current_match]\nbg = '#102030'\n",
        )
        .unwrap()
        .search;
        assert_eq!(styles.matches, defaults.matches.fg(Color::Cyan));
        assert_eq!(
            styles.current_match,
            defaults.current_match.bg(Color::Rgb(16, 32, 48))
        );
    }

    #[test]
    fn rejects_invalid_colors_and_toml() {
        for text in [
            "[jump_hints]\nfg = 'not-a-color'",
            "[jump_hints]\nbg = true",
            "[search_matches]\nfg = 'not-a-color'",
            "search_current_match = false",
            "[",
        ] {
            assert!(Config::parse(text).is_err());
        }
    }
}
