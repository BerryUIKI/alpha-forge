# ADR-0012: Trunk-Based Development on a Single `main` Branch

- **Status:** Accepted
- **Date:** 2026-11-30
- **Supersedes:** [ADR-0011](0011-dev-default-release-line.md)

## Context

ADR-0011 moved the default branch to `dev` on 2026-11-13 and froze `main` at
`f3baf81` as a historical snapshot. That left the repository with two
long-lived branches that were not related to each other:

- `main` and `dev` **diverged on 2026-08-02** and never reconverged.
- At consolidation time `dev` carried 314 commits `main` did not have, and
  `main` carried 16 commits `dev` did not have.
- Those 16 commits were **parallel reimplementations** of the same milestones.
  For example, `main` gained an `apps/cli` front end through PRs #251 and #254,
  while `dev` independently gained one through PR #261. `main` also carried
  `agent/openai_runtime.rs`, `context_test.rs`, and `artifact.html`, none of
  which exist on `dev`.
- A three-way merge produced **74 conflicting files** and would have **deleted
  74 files** from `main`.

In practice the two branches were two parallel worlds, not a fast-forward
relationship. Keeping both invited accidental merges that would silently discard
one line's work.

Every PR that "landed on `main`" during 2026-11 had actually been merged into
`dev` and then squash-merged into `main`, which is why `main` looked populated
while remaining structurally unrelated to `dev`.

## Decision

Adopt **trunk-based development with a single `main` branch**.

1. `origin/main` was force-updated to the tip of `dev` (`7a7ff85`), making
   `main` the single trunk containing the complete product history.
2. `main` is restored as the repository default branch.
3. The `dev` branch is deleted locally and remotely.
4. The retired `main` history is preserved at branch and tag
   `main-legacy-2026-11-30` (`f3baf81`). It is **not** to be merged.
5. Short-lived `feature/*`, `fix/*`, `docs/*`, `refactor/*`, `test/*`, and
   `chore/*` branches are created from `main` and PR back into `main`.

## Consequences

**Positive**

- One branch, one release line, no possibility of a two-track divergence.
- The complete history (research, financial, options, Goose, CLI, sentiment)
  lives on the default branch.
- Feature branches have an unambiguous base and target.

**Negative / accepted costs**

- The 16 commits unique to the retired `main` are not on the trunk. Their
  content is superseded by equivalent work on `dev`, but any genuinely unique
  fragment (for example `agent/openai_runtime.rs`) is now reachable only through
  `main-legacy-2026-11-30`. Recovering any of it requires an explicit port, not
  a merge.
- Rewriting `main` required temporarily lifting branch protection
  (`enforce_admins` and `allow_force_pushes`). Protection was restored
  immediately afterwards, and `enforce_admins` was subsequently turned off for
  good — see the amendment below.
- Contributors who had local `dev` checkouts must switch to `main`:
  `git fetch origin && git checkout main`.

## Branch protection on `main` (restored 2026-11-30)

- Required status checks: `Analyze (javascript-typescript)`, `Analyze (rust)`
  (strict).
- Required pull request reviews: 1 approval, dismiss stale reviews.
- `enforce_admins` **off** (changed 2026-11-30): an administrator may merge
  without a second approval via `gh pr merge --admin`. Required status checks
  are still enforced, including against administrators, while checks are
  running.
- Linear history required; force pushes and deletions denied; conversation
  resolution required.

**Amendment (2026-11-30):** this ADR originally recorded `enforce_admins` as
on. It was turned off on the same day because the repository is maintained by a
single account, which made every PR unmergeable without lifting protection
first. The remaining rules — required checks, linear history, no force pushes,
no deletions — are unchanged, so the trunk is still protected; only the
second-approver requirement is now admin-bypassable.

## Related

- [ADR-0011](0011-dev-default-release-line.md) — superseded by this record.
- `docs/GIT_WORKFLOW.md` — operational workflow, updated to match.
