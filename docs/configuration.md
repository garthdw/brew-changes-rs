---
title: Configuration
description: The files and variables that set brew-changes' keys, themes and GitHub token.
page_type: reference
weight: 30
---

# Configuration

brew-changes reads two optional files from its configuration folder:

| System | Folder |
|--------|--------|
| Any, with `XDG_CONFIG_HOME` set | `$XDG_CONFIG_HOME/brew-changes` |
| macOS | `~/Library/Application Support/brew-changes` |
| Linux | `~/.config/brew-changes` |

It reports unknown keys and values it can't read when it starts, and ignores them.

## Keys

`keymap.json` changes the keys in the list. Each entry maps a key name to an action, or to `null` to unbind the key:

```json
{
  "main": {
    "x": "quit",
    "q": null
  }
}
```

Key names are characters such as `"j"` and `"K"`, and names such as `"ctrl+e"`, `"esc"`, `"enter"` and `"up"`.

| Action | Default keys |
|--------|--------------|
| `move-up` | `↑`, `k` |
| `move-down` | `↓`, `j` |
| `prev-item` | `K`, `{` |
| `next-item` | `J`, `}` |
| `half-page-up` | `Ctrl+u` |
| `half-page-down` | `Ctrl+d` |
| `page-up` | `PgUp` |
| `page-down` | `PgDn` |
| `toggle-expand` | `Enter` |
| `open-homepage` | `o` |
| `open-github` | `g` |
| `open-changelog` | `c` |
| `upgrade-current` | `u` |
| `upgrade-all` | `a` |
| `pick-theme` | `t` |
| `help` | `?` |
| `quit` | `q`, `Ctrl+C` |

## Themes

`theme.json` chooses the theme, and changes the colours of any theme:

```json
{
  "theme": { "dark": "Monokai Extended Origin", "light": "InspiredGitHub" },
  "themes": {
    "InspiredGitHub": { "link": { "fg": "#0366d6", "underline": false } },
    "Solarized (dark)": { "border": "#586e75", "selected": { "reversed": true } },
    "mine": { "syntax": "base16-mocha.dark", "accent": "#ff79c6" }
  }
}
```

`theme` is one of:

- A theme name, used on any background. brew-changes then doesn't ask the terminal for its background colour.
- A `dark` and `light` pair, chosen by the terminal's background. Leave either out to keep its default.

`--theme NAME` and the `t` picker override it for one run.

`themes` changes the colours of a built-in theme, or defines a new one. A new theme's `syntax` names the built-in theme whose syntax highlighting and colours it starts from. You can configure a theme without choosing it.

### Built-in themes

The built-in themes are [bat's](https://github.com/sharkdp/bat), through [two-face](https://crates.io/crates/two-face). Each colours the list, headings, links and code to match its syntax highlighting.

These seven have hand-tuned colours: `base16-ocean.dark`, `base16-eighties.dark`, `base16-mocha.dark`, `base16-ocean.light`, `InspiredGitHub` (the light default), `Solarized (dark)` and `Solarized (light)`.

The rest take their colours from the theme's own colours for strings, numbers, functions and comments:

- `ansi`, `base16` and `base16-256`, which use the terminal's own colours
- `Catppuccin Frappe`, `Catppuccin Latte`, `Catppuccin Macchiato` and `Catppuccin Mocha`
- `Coldark-Cold`, `Coldark-Dark`, `DarkNeon`, `Dracula` and `GitHub`
- `gruvbox-dark`, `gruvbox-light` and `1337`
- `Monokai Extended`, `Monokai Extended Bright`, `Monokai Extended Light` and `Monokai Extended Origin` (the dark default)
- `Nord`, `OneHalfDark`, `OneHalfLight`, `Sublime Snazzy`, `TwoDark` and `zenburn`

### Styles

Each theme in `themes` can set these styles:

| Style | Applies to |
|-------|------------|
| `accent` | The cursor's marker |
| `border` | The borders of the changelog and popups |
| `muted` | Hints, status and upgraded packages |
| `error` | Errors and failed upgrades |
| `version` | Versions in the list |
| `heading` | Headings in a changelog, other than the first level, and list bullets |
| `title` | First-level headings in a changelog |
| `code` | Inline code in a changelog |
| `code-block` | Code blocks in a changelog |
| `link` | Links in a changelog |
| `header` | The "Outdated packages:" heading and the name in help. Bold by default. |
| `selected` | Added to the highlighted row. Bold by default. |

A style is a foreground colour, or an object with any of `fg`, `bg`, `bold`, `dim`, `italic`, `underline`, `strikethrough` and `reversed`. Only the attributes you give change, so `{"bold": false}` keeps the default colour.

A colour is a name such as `"red"` or `"lightblue"`, a hex colour such as `"#rrggbb"`, or a 256-colour index such as `"39"`.

## GitHub token

| Variable | Effect |
|----------|--------|
| `GITHUB_TOKEN`, `GH_TOKEN` | A GitHub token, which raises the API's limit from 60 requests an hour. |

With neither set, brew-changes uses the token of the [`gh`](https://cli.github.com) command-line tool, after you sign in with `gh auth login`.
