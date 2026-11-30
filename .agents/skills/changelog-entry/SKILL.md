---
name: changelog-entry
description: Load after finishing a change under mingling/, mingling_core/, mingling_macros/, mingling_pathf/ or mingling_cli/ to record it with cargo changelog, then regenerate CHANGELOG.md. Skip dev/, examples/ and docs-only changes.
---

Load this after the work is done, before committing. `dev/CHANGELOG-DETAILS.md` is written by
hand; `CHANGELOG.md` is generated from it by `cargo changelog` and never edited by hand.

## Scope

Shipped code (`mingling/`, `mingling_core/`, `mingling_macros/`, `mingling_pathf/`,
`mingling_cli/`) needs an entry. `dev/`, `examples/`, docs, comments and tests do not.

The scope is the directory path, primary first: `["mingling", "picker", "arg"]`. If this
version's `(Unreleased)` section already has an entry whose scope is a prefix of the change,
amend it by hand instead of writing a draft. A change inside what this version introduced is
never `breaking`.

## Steps

1. Commit the change.
2. `cargo changelog write-reset`
3. Fill `__CHANGELOG_DRAFT.md`.
4. `cargo changelog write`
5. Review and commit both files.

## Draft

```markdown
---
summary: One line, no trailing period
category: bugfix
scope: ["mingling", "picker"]
breaking: false
---

What changed and why. A breaking change also says what a caller must do.
```

Categories: `bugfix`, `optimized`, `feature`, `refactor`. `breaking` is a flag, not a category.

## Release

`cargo changelog archive` seals and dates the newest `(Unreleased)` section. `cargo changelog
set-version <VERSION>` moves the workspace, its path dependencies and the lock. Commit both
changelog files before tagging.

Never: run `archive` or `set-version` for an ordinary change, edit `CHANGELOG.md` by hand
(run `cargo changelog render-summary`), edit entry numbers or order, or record a `dev/`,
`examples/` or docs-only change.
