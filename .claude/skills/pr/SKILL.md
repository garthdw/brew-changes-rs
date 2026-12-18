---
name: pr
description: Open, update or stack pull requests in brew-changes. Covers the checks, what the description says, TUI screenshots from before and after for a visible change, checking a stacked base still exists, and updating pushed branches without rewriting them. Use before any `gh pr create`, and when adding commits to an open PR.
---

# Pull requests

## Before opening it

1. Run the check line in `AGENTS.md`, and `scripts/docs` if the docs changed.
2. Read `git diff <base>...HEAD`. Look for a doc page that is now wrong, and names or tokens from a real machine.
3. For a change to how changelogs are found or trimmed, run `validate-changelogs` over the top packages on the base and on the branch, and compare (`docs/contributing/testing.md`).
4. For a change to the interface, try it with `scripts/run-with-fake-brew.sh` in tmux.

## Description

Follow `.github/pull_request_template.md`. `gh pr create --body-file` skips the template, so write its sections yourself:

- **What changes, and why**, in a sentence or two, then bullets. Say what the user sees, not which functions changed.
- `Closes #N` or `Part of #N`, and `Stacked on #M`, where they apply.
- **Checks:** what you ran and what you tried live. For `validate-changelogs`, give the counts on the base and the branch, and name each package whose result changed. Always say what you couldn't check.
- **Screenshots**, for a change to what the interface draws, as below.

For a change made for speed, give the timings before and after (`BREW_CHANGES_TIMING`), and what they were measured on.

Set the milestone of the issue it closes.

## Screenshots

A change to what brew-changes draws needs a picture from before and one from after: the same packages, terminal size and keys, so only the change differs.

1. Take "before" from a build of the base, in a worktree in the scratchpad: `git worktree add <scratchpad>/base <base>`. If you are only starting the change, take it first instead.
2. Run the fake brew, which shows made-up packages and never your own, in a detached tmux session of a fixed size:

   ```sh
   tmux new -d -s brew-changes-shot -x 100 -y 30 scripts/run-with-fake-brew.sh --theme "Monokai Extended Origin"
   ```

   It still reads your `keymap.json` and `theme.json`, so pass the same `--theme` for both pictures. Send the keys that reach the state to show with `tmux send-keys`. Images in a changelog don't survive a tmux capture: say so if the change is to them.
3. Save the screen as a PNG, which needs `rsvg-convert` (`brew install librsvg`):

   ```sh
   tmux capture-pane -p -e -t brew-changes-shot > after.txt
   python3 -I scripts/ansi2svg.py after.txt after.svg
   rsvg-convert -z 1.5 after.svg -o after.png
   ```

4. Look at each PNG before you attach it.
5. Reference them in the body file as `![what it shows](./after.png)`, and pass each to `gh pr create` or `gh pr edit` with `--attach ./after.png`. gh uploads them and rewrites the references.

Keep them in the scratchpad, not the repository.

## Stacked PRs

- Before `gh pr create`, run `git fetch --prune` and `git ls-remote --exit-code --heads origin <base>`. If the base is gone it was merged, so target `main`.
- To fix a lower PR, commit on its branch, then merge it into each branch above, in order. Never force push.
- Merge a stack bottom-up, retargeting each PR to `main` (`gh pr edit N --base main`) before merging it: deleting a merged base branch closes the PRs stacked on it.

## Adding commits

Check `gh pr view N --json state` first: pushing to a merged PR's branch makes commits that no PR will merge. If it has merged, branch from `origin/main` and open a new one.
