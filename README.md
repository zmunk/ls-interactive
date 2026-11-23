# ls-interactive

## Extra `eza` flags

By default, `ls-interactive` runs plain `eza`. Press `.` to toggle hidden entries and `m` to toggle sorting by modification time. Extra command-line arguments are passed directly to `eza` on every listing refresh. For example:

```sh
ls-interactive --group-directories-first --ignore-glob '*.tmp'
```

Use flags that preserve one entry per line. Pass `-l --color=always` if you want details and colors. Avoid layout modes such as `--tree` and path operands; the app manages which directory is listed.

## Filename search

Press `/` to search filenames as you type, then Enter to select the first match. Use `n` and `N` to move between matches without wrapping, `/` to edit the query, and Esc to leave search. Matching is case-insensitive and does not hide other rows.

## Configuration

Set search colors in `~/.config/ls-interactive/config.toml`. These are the defaults; the ordinary match background inherits the listing color unless you set `bg`.

```toml
[search_matches]
fg = "#E879F9"

[search_current_match]
fg = "black"
bg = "#E879F9"
```

Jump mode is currently disabled. If re-enabled, its hint colors can be customized in the same file:

```toml
[jump_hints]
fg = "#FFB454"
bg = "reset"
```

Colors can be named (e.g. `"magenta"`) or written as `"#RRGGBB"`. Use
`"reset"` for the terminal's default color. Restart the app to apply changes.
