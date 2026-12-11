---
name: pr-screenshots
description: Use when about to create or open a pull request in the losos repository, or when a losos change touches the admin UI or the wizard, to capture before and after screenshots with admin-ui/app/tests/handbook-screens.ts.
---

# Screenshots before a losos PR

## Context

The handbook-screens bot is gone, so the
agent runs its script now. The PR template
still wants before and after images of every
screen a change alters.

## Rules

1. Before `gh pr create`, judge whether the
   change is visible: admin UI, wizard,
   themes, fonts, handbook pages.
2. For a visible change, from
   `admin-ui/app`: `bun install
   --frozen-lockfile`, `bun run build`, then
   `bun tests/handbook-screens.ts /tmp/pr-after`
   with an optional name filter.
3. Pass a `[name]` filter for the screens
   you touched. A full run is minutes; do it
   only for a global change.
4. Take the before shots from base in a
   worktree, never by discarding your work:
   `git worktree add /tmp/losos-base origin/main`,
   build there, run the same command into
   `/tmp/pr-before`.
5. Compare by filename; keep only screens
   whose PNG differs, one Before and one
   After, same window size and state.
6. Commit the pairs under
   `.github/screenshots/<topic>/{before,after}/`
   and embed them with raw URLs pinned to a
   commit SHA, never to a branch.
7. Fill every other section of
   `.github/pull_request_template.md` too.
8. When nothing is visible, write
   "No visible change." and why, and skip
   the script.
9. When the script cannot run, say why
   under Tested; never skip silently.
10. Regenerate a bad shot. Never crop or
    retouch a PNG by hand.
11. Remove the worktree and `/tmp` output
    afterwards with `git worktree remove`.

## Rationalizations to reject

| Excuse | Why it fails |
|---|---|
| "The change is small" | A one-word label shift is visible. |
| "The bot will take them" | The bot is gone. |
| "Playwright cannot run here" | Say so under Tested; do not skip silently. |
| "Before equals after" | Then say no visible change, with why. |
| "I will fix it in an editor" | The next run regenerates it; fix the source. |

## Target audience

- **New to the repo**: copy the filtered
  commands exactly.
- **Familiar**: recheck the filter after a
  rename.
- **Experienced**: still take before shots
  from base.
- **Matus**: the last three, and wants it to
  read like he wrote it.

## Post-run checklist

- [ ] Script run on branch and on base?
- [ ] Only differing screens kept?
- [ ] Raw URLs pinned to a commit?
- [ ] Table filled, or the reason given?
- [ ] Worktree and `/tmp` output removed?
