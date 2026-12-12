# Branch Protection Rules

**Date**: 2026-08-01
**Updated**: 2026-11-30
**Status**: Active
**Author**: Berry Wahlberg

---

## Summary

Branch protection is configured on `main`, the single trunk. AlphaForge uses
trunk-based development: there is no `dev` branch. See
[ADR-0012](DECISIONS/0012-trunk-based-development.md) for why the branch model
changed on 2026-11-30 and [`GIT_WORKFLOW.md`](GIT_WORKFLOW.md) for the
operational workflow.

---

## Protected Branches

### `main` Branch - Default, Integration, and Release

**Active protection** - enforced by GitHub

| Rule | Status | Details |
|------|--------|---------|
| 🔒 **No Direct Pushes** | ✅ Enforced | All changes must go through Pull Request |
| 🧪 **Required Status Checks** | ✅ Required | `Analyze (javascript-typescript)` and `Analyze (rust)`, strict |
| 👥 **Required Reviews** | ✅ Required | Minimum 1 approval; stale reviews dismissed |
| 💬 **Conversation Resolution** | ✅ Required | All discussions must be resolved |
| 📏 **Linear History** | ✅ Required | Squash merge or rebase only |
| 🔐 **Admin Enforcement** | ⚠️ Off | Administrators may bypass the review requirement (`gh pr merge --admin`) |
| 🚫 **No Force Pushes** | ✅ Blocked | Cannot overwrite history |
| 🗑️ **No Deletions** | ✅ Blocked | Branch cannot be deleted |

**Practical consequence:** admin enforcement is off while one approval is
required, so an administrator can merge a PR that has passing checks without a
second pair of eyes (`gh pr merge --admin`). Everyone else still needs the
approval. Force pushes and branch deletion remain blocked for administrators
too.

This exact configuration was restored on 2026-11-30 after being temporarily
lifted to rewrite `main`.

### `main-legacy-2026-11-30` - Retired History

Holds the retired `main` line at `f3baf81`. It exists only so that history
discarded during trunk consolidation remains recoverable.

- Do not merge, rebase, or branch from it.
- Do not delete it.
- If content is needed, port it deliberately as a new change on `main`.

### `feature/portfolio-integration` - Retained Historical Branch

A long-lived historical branch kept under protection. It is not a development
target and no new work should branch from it.

---

## Workflow

### Standard Development Process

```bash
# 1. Start from main
git checkout main
git pull origin main

# 2. Create a short-lived branch
git checkout -b feature/my-feature

# 3. Develop and commit
git add .
git commit -m "feat: describe the change"

# 4. Run checks before pushing
pnpm lint && pnpm typecheck && pnpm test
cargo fmt --check && cargo clippy --all-targets --all-features -- -D warnings && cargo test --workspace

# 5. Push and open a PR to main
git push -u origin feature/my-feature
gh pr create --base main

# 6. After approval and CI pass, squash merge
gh pr merge <number> --squash --delete-branch

# 7. Tag a release from the accepted commit on main
git checkout main && git pull origin main
git tag -a v0.1.0 -m "Release v0.1.0"
git push origin v0.1.0
```

---

## CI Status Checks

### Required on `main`

- `Analyze (javascript-typescript)`
- `Analyze (rust)`

### Also expected before merge

- **Quality Gates**: frontend and Rust quality gates (`pnpm lint`,
  `pnpm typecheck`, `pnpm test`, `cargo fmt --check`, `cargo clippy -D warnings`,
  `cargo test --workspace`)

These run on every pull request. Only the two CodeQL checks are configured as
required rules.

---

## Team Guidelines

### Before Creating a PR

1. ✅ Ensure all tests pass locally
2. ✅ Run linting and formatting
3. ✅ Update documentation if needed
4. ✅ Write/update tests for new code
5. ✅ Keep PR focused and minimal (< 800 lines)

### During PR Review

1. ✅ Respond to all comments
2. ✅ Make changes in new commits
3. ✅ Keep PR updated with the target branch
4. ✅ Resolve all conversations

### After Merge

1. ✅ Delete the feature branch
2. ✅ Update local repository
3. ✅ Start the next task from updated `main`

---

## Emergency Procedures

### Hotfix After a Release

Fix released issues on a short-lived branch from `main`:

```bash
git checkout main && git pull origin main
git checkout -b fix/urgent-issue
# ... fix and commit ...
git push -u origin fix/urgent-issue
gh pr create --base main
```

Then rebase any open feature branch on `origin/main`.

### Rewriting `main`

`allow_force_pushes: false` still applies to administrators, so a rewrite needs
protection lifted even though admin bypass is enabled for normal merges:

```bash
gh api --method DELETE repos/<owner>/<repo>/branches/main/protection
# ... perform the rewrite ...
# restore the exact previous configuration immediately afterwards
```

Always archive the discarded tip first (branch + tag), and restore protection in
the same session. This was the procedure used on 2026-11-30 and is documented in
ADR-0012 for audit.

### Bypassing the review requirement

`enforce_admins` is off, so an administrator can merge without a second approval:

```bash
gh pr merge <number> --squash --delete-branch --admin
```

Required status checks are still enforced when protection is active; GitHub
refuses even an admin merge while required checks are still running. Use this
for solo maintenance, and prefer a real approval whenever a second reviewer is
available.
