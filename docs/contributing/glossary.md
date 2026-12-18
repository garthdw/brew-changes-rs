---
title: Glossary
description: The terms that brew-changes' docs and code use, each with one meaning.
page_type: reference
weight: 60
---

# Glossary

Use these terms with these meanings. When a page introduces a new term, add it here. The "In code" column names the code's word, where it differs.

| Term | Meaning | Not | In code |
|------|---------|-----|---------|
| package | A Homebrew formula or cask. | app, program | `Package` |
| changelog | A project's record of changes, from a file, a web page, releases or tags. | release notes, history | `Changelog` |
| changelog source | Where a package's changelog comes from: a URL or a repository on a forge. | provider | `Source` |
| forge | A site that hosts repositories, such as GitHub or Codeberg. | host | `Forge` |
| known package | A package with an entry in `changelog_config.json`. | override | `config` |
| expand | Show a package's changelog in the list. | open | `toggle-expand` |
