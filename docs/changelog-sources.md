---
title: Changelog sources
description: How brew-changes finds each package's changelog and picks the part between two versions.
page_type: concept
weight: 40
---

# Changelog sources

brew-changes looks for a package's changelog only when you expand it, so the list opens without any requests.

## Where it looks

1. **An entry in its list of known packages.** Some packages publish their changelog outside their repository, or have no repository brew-changes can find. The list points at the page, or names the repository. It ships inside brew-changes, so a fix arrives with an update.
2. **The package's repository.** brew-changes finds it in the homepage, source or head URL that Homebrew records. It recognises GitHub, GitLab (`gitlab.com` and any `gitlab.*` host), Codeberg and Tangled.

In the repository, it takes the first of these that exists:

1. A changelog file in the top folder: `CHANGELOG`, `CHANGES`, `HISTORY` or `NEWS`, with `.md`, `.rst` or no extension.
2. The repository's releases.
3. Its tags, when it has no releases.

A package with neither shows that it has no changelog source. Press `o` to open its homepage instead.

## Which part it shows

brew-changes shows the part of the changelog after your installed version, up to the new version. It finds each version's heading in the Markdown, or in the page converted to Markdown when the changelog is HTML. It matches releases and tags by their names in the same way.

Projects write versions differently. An entry in the list of known packages can:

- describe the project's version headings
- rewrite Homebrew's version into the project's form
- say that the changelog lists releases oldest first

## When a changelog is wrong

If brew-changes shows the wrong part, or finds nothing for a package that has a changelog, [open an issue](https://github.com/garthdw/brew-changes-rs/issues/new). Give the package's name and where its changelog is. [Add a changelog source](contributing/add-a-changelog-source.md) explains how to fix it yourself.
