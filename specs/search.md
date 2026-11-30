# Filename search

Add two modes to `ls-interactive`: Search Query and Search Navigate. Search highlights and navigates the current listing without filtering it.

## Search Query

- From Normal, press `/` to start with an empty query. Save the current selection by entry path for restoration if search ends without a selected match.
- From Search Navigate, press `/` to edit the existing query. Printable characters append to the query (`/` included); Backspace deletes the last character and Ctrl-U clears the query. These keys do not trigger Normal actions.
- Update highlights and the match count as the query changes. If the first matching row is below the viewport midpoint, scroll down to center it. If there are no matches (including an empty query), scroll to the top. Otherwise keep the viewport in place. Do not show the stronger current-match highlight while editing.
- Enter with a nonempty query enters Search Navigate and selects the first matching row in listing order. If no rows match, clear the selection. Enter with an empty query exits to Normal as if canceled.
- Esc exits to Normal, clears the query, and restores the selection from before search began. Ctrl-C quits; `q` is query text.

## Search Navigate

- `n` and `N` select the nearest matching row after and before the selected row, respectively, whether or not the selected row itself matches. If there is no such match, do nothing: no wraparound and no warning.
- `j`/`k`, `gg`/`G`, and Ctrl-U/Ctrl-D move the selection as in Normal and may land on non-matching rows. If nothing is selected, `j`/`k` and Ctrl-U/Ctrl-D select the pre-search entry using the Esc restoration rules below instead of moving.
- Enter, `.`, `m`, `y`/`Y`, and `e` retain their Normal behavior and act on the selected row, whether or not it matches. `q` and Ctrl-C quit. Esc exits search instead of quitting, clears the query, and keeps the selected row.
- With zero matches, show no selection. While nothing is selected, `n`/`N`, Enter, `e`, and `y`/`Y` are no-ops; motion keys, `.`, `m`, `/`, Esc, and the quit keys remain available. Never fall back to acting on the first row.
- If Esc exits without a selected match, restore the pre-search entry if it still exists. If it no longer exists, select the first row, or leave the selection empty if the listing is empty.

## Listing refreshes

- After `.` (toggle hidden entries), `m` (toggle sort), or returning from the editor, reapply the query to the refreshed listing. Keep the same entry selected by path if it still exists, even if it does not match. Otherwise, select the first match, or clear the selection if none match.
- If Enter successfully changes directories, clear the query and return to Normal with the usual initial selection for the new directory. Copy notifications, redraws, and terminal resizes do not reset the search or selection.

## Matching and display

- Match a literal, case-insensitive substring of the filename only, not icons, metadata, or paths. An empty query has no highlights and does not match every row.
- Count matching rows, not occurrences. Highlight all matching text on every matching row. In Search Navigate, use a more prominent style for matching text on the selected row; in Search Query, use only the ordinary match style. Ordinary matches use bold text and a foreground color without an added underline. The current match also has a background highlight. Each style accepts optional `fg` and `bg` overrides in the configuration file (`[search_matches]` and `[search_current_match]`). Preserve the existing listing styles outside matched text.
- Show the query, matching-row count (including zero), and relevant keys in the footer. Replace any `/` jump hint with a search hint; the existing jump mode is disabled.
