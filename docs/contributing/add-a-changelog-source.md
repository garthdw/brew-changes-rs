---
title: Add a changelog source
description: Add or fix an entry in the list of known packages, and check it against the real changelog.
page_type: guide
weight: 20
---

# Add a changelog source

When brew-changes can't find a package's changelog, or shows the wrong part, add an entry for it to [`crates/brew-changes-core/src/changelog_config.json`](https://github.com/garthdw/brew-changes-rs/blob/main/crates/brew-changes-core/src/changelog_config.json). The `_comment` at the top of the file describes every field in full.

1. Find out why it fails:

   ```sh
   just validate --filter NAME
   ```

2. Add an entry under the package's name. A formula from a third-party tap needs its full name, such as `dart-lang/dart/dart`. Use the fewest fields that work:

   | Field | Use it when |
   |-------|-------------|
   | `repo` | The package has a repository that its Homebrew URLs don't mention. Give `owner/repo` for GitHub, or the repository's URL for another forge. |
   | `url` | The changelog isn't in a repository. Point at the page. |
   | `version` | The changelog writes versions differently, such as `{major.minor}` for a project that drops the patch number. |
   | `heading` | brew-changes doesn't recognise the version headings. Describe the whole heading line, with `{version}` and `{*}` for any text. If the page covers one release and opens with menus, name its first section instead. |
   | `order` | The changelog lists releases oldest first (`oldest-first`), or mixes the two (`mixed`). Needs a `heading`. |
   | `prerelease` | The package is a preview channel, whose releases GitHub marks as pre-releases. |
   | `commits` | The project has no changelog, releases or tags, and its version ends in the time of a commit. |

   For example, Alfred publishes its changelog on its site, with headings such as "Alfred 5.5":

   ```json
   "alfred": { "url": "https://www.alfredapp.com/changelog/", "heading": "Alfred {version}" }
   ```

3. Run the same command again, and check where it says the part ends.
4. Run it over the most-installed packages, so a change to a shared entry doesn't break another:

   ```sh
   just validate 200
   just validate 200 -cask
   ```
