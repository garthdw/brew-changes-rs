---
title: Writing docs
description: Where a page goes, which type it is, and the style every page follows.
page_type: reference
weight: 50
---

# Writing docs

These rules apply to every page under `docs/`. They build on the [Google developer documentation style guide](https://developers.google.com/style), with British spelling. Run `scripts/docs` to check a change against the rules that a linter can check.

When a change to the code makes a page wrong or incomplete, update the page in the same change.

## Readers

Pages outside `contributing/` are for people who use brew-changes. `architecture.md` and the pages in `contributing/` are for people who change brew-changes.

## Page types

Each page has one type, which decides what it contains:

| Type | Answers | Contains |
|------|---------|----------|
| `overview` | Where do I go next? | A short description, and links to the pages of the section. |
| `concept` | How does this work, and why? | Behaviour, reasons, limits and short examples. |
| `guide` | How do I do this? | Prerequisites, steps that start with a verb, and how to check the result. |
| `reference` | What exactly does this accept or do? | Tables of settings, commands and fields. |

Don't mix types on a page. Link from one page to another instead. When a page grows past about 200 lines, split it by topic.

## Front matter

Start every page with its title, one sentence on what it tells the reader, its type and its place in the sidebar:

```yaml
---
title: Configuration
description: Every setting, what it does and its default.
page_type: reference
weight: 30
---
```

The `#` heading repeats the title for readers on GitHub. The site hides it.

A folder becomes a section in the sidebar. Give it an `_index.md` of type `overview`, whose `weight` places the section; the weights of the pages inside order them within it. The site's Previous and Next links follow the sidebar, through section pages and across sections.

## Links and images

- Name files in lowercase with hyphens, such as `getting-started.md`.
- Link to other pages with relative links to the `.md` file, which work on GitHub and on the site.
- Link to files outside `docs/` by their GitHub URL, because the site holds only `docs/`.
- Use the page's title, or words that describe it, as the link text.
- Draw diagrams in `mermaid` code blocks. Use an image only for a screenshot, with alt text that says what it shows.

## Sentences

- Use the active voice and the present tense.
- Address the reader as "you". Don't write "we" or "I".
- Give each sentence one idea, in fewer than 30 words.
- Start each page and paragraph with what the reader most needs.
- Put a condition before its instruction: "To see every option, run `--help`."
- Use the words of the [glossary](glossary.md), and one word for one thing.
- Explain a term where it first appears, or use a plainer word.
- Describe brew-changes as it is now. History belongs in commit messages.
- Leave out words that add nothing, such as "simply", "just" and "note that".

## Formatting

- Write headings in sentence case, and don't go deeper than `###`.
- Put code, file names, settings, keys and values in code font.
- Give each code block a language. Use `text` for output.
- Use a list for three or more parallel items, and a table for items that share properties.

## Spelling

Use British spelling: colour, behaviour, recognise, centre. Vale checks the common words. Add a product or tool name that Vale flags to `.vale/styles/config/vocabularies/Project/accept.txt`.

## Check a change

1. Run `scripts/docs`. It lints the pages with Vale, checks the links and the Mermaid diagrams, and builds the site. The docs have no warnings, so fix any that it prints.
2. Run `scripts/docs serve`, and read the page at `http://localhost:1313/brew-changes-rs/`.

`scripts/docs` needs `vale`, `hugo`, `go` and `npx`: `brew install vale hugo go node`.

`docs-site/` holds the [Hugo](https://gohugo.io) project that builds the site, on the [Hextra](https://imfing.github.io/hextra/) theme. Its layouts, the checks and the Vale rules come from [docs-kit](https://github.com/garthdw/docs-kit), which `docs-site/go.mod` pins. The `docs` workflow checks the docs on each pull request that changes them, and publishes the site to GitHub Pages when a release is published. The site describes the latest release, so a change on `main` waits for the next one. To fix a page sooner, run the workflow by hand on a branch or tag that has the fix.
