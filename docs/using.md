---
title: Review and upgrade
description: Read the changelogs of outdated packages and upgrade them from the list.
page_type: guide
weight: 20
---

# Review and upgrade

1. Run `brew changes`. It lists every outdated formula and cask, with the installed and new versions. It fetches nothing yet, so the list opens at once.
2. Move to a package with `j`/`k` or `↓`/`↑`, and press `Enter` to expand it. brew-changes fetches its changelog and shows the part between your version and the new one. [Changelog sources](changelog-sources.md) says where it looks.
3. Keep moving with `j`/`k` or `↓`/`↑` to scroll through the expanded changelog; at the top or bottom of its notes, movement hands off to the previous or next package. Use `J`/`K` (or `}`/`{`) to jump straight to the next or previous package header, `Ctrl+d`/`Ctrl+u` for half-page scrolling, `PgDn`/`PgUp` for full-page scrolling, or press `c` to open the whole changelog in your browser.
4. Upgrade:
   - Press `u` to upgrade the highlighted package in place. If the upgrade fails, the row shows `[upgrade failed]`; expand it to see brew's output.
   - Press `a` to quit and upgrade every outdated package.
   - Press `q` to quit without upgrading.

## Keys

| Key | Action |
|-----|--------|
| `↑`/`↓`, `k`/`j` | Move between packages, or scroll through an expanded changelog |
| `K`/`J`, `{`/`}` | Jump straight to the previous or next package header |
| `Ctrl+u`/`Ctrl+d` | Scroll half a page up or down |
| `PgUp`/`PgDn` | Scroll a full page up or down |
| `Enter` | Expand or collapse the changelog |
| `o` | Open the package's homepage, or its repository, in the browser |
| `g` | Open the package's GitHub repository |
| `c` | Open the package's changelog |
| `u` | Upgrade the highlighted package, in place |
| `a` | Quit and upgrade every outdated package |
| `t` | Pick a theme, previewed as you move; the choice isn't saved |
| `?` | Show help. In help, `l` shows the licences of the bundled syntaxes and themes |
| `q`, `Ctrl+C` | Quit without upgrading |

To change a key, see [Keys](configuration.md#keys) in Configuration. The footer and the help show the keys you set.

## Options

| Option | Effect |
|--------|--------|
| `--theme NAME` | Use the theme `NAME` for this run, in place of the one in `theme.json`. |
| `--version` | Print the version and exit. |
