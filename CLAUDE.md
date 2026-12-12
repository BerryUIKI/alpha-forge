# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

`AGENTS.md` is the authoritative engineering ruleset for this repository and takes precedence over
this file. Read it before implementing. This file covers the operational and architectural detail
that is not obvious from any single file.

## Product boundary (do not violate)

AlphaForge is a desktop-first investment **research** workspace (Tauri 2 + Rust + React). It never
executes trades and must never let an agent make or execute investment decisions autonomously. Any
feature should strengthen the loop: Information → Knowledge → Thesis → Decision → Validation →
Review → Improvement.

## Setup and commands

Prerequisites: Node 22 (`.node-version`), pnpm 9.0.0 via Corepack, Rust stable (MSVC on Windows).

```powershell
corepack pnpm install --frozen-lockfile
```

```powershell
pnpm dev          # full desktop app (Tauri, runs `pnpm dev:web` for Vite on port 5173)
```

```powershell
pnpm dev:web      # frontend only in a browser (no Rust, most IPC calls will fail)
```

```powershell
pnpm lint         # eslint over .ts/.tsx (src-tauri is ignored)
```

```powershell
pnpm typecheck    # tsc --noEmit for @alpha-forge/desktop
```

```powershell
pnpm test         # vitest run (all workspace packages)
```

```powershell
pnpm vitest run apps/desktop/src/app/router.test.tsx   # one frontend test file
```

```powershell
cargo clippy --all-targets --all-features -- -D warnings
```

```powershell
cargo test --workspace
```

```powershell
cargo test -p alpha-forge thesis          # one Rust test module/target (package name is `alpha-forge`)
```

```powershell
node scripts/check-ipc-registration.mjs
```

```powershell
node scripts/check-option-ipc-registration.mjs
```

Also available: `cargo fmt --check`, `pnpm format`, `./scripts/check.sh` (typecheck + lint + fmt +
clippy), `pnpm test:smoke` (packaged-flow assertions), `cargo bench -p alpha-forge` (Criterion,
`portfolio_scale_benchmark`), `pnpm release:package` / `pnpm release:verify`.

CI (`.github/workflows/quality-gates.yml`) runs exactly: `pnpm lint`, `pnpm typecheck`, `pnpm test`,
the option IPC parity script, `cargo fmt --check`, clippy with `-D warnings`, `cargo test --workspace`.

## IPC contract (the most common source of breakage)

Every new backend capability crosses five layers and all five must be updated together:

```
React component
  → apps/desktop/src/lib/desktop-api/<domain>.ts   wrapper: invoke() + Zod parse of `unknown`
  → apps/desktop/src-tauri/src/commands/<domain>.rs #[tauri::command], thin: validate → service → DTO
  → apps/desktop/src-tauri/src/services/*.rs        business rules
  → apps/desktop/src-tauri/src/database/repositories/*.rs  all SQL
  → SQLite
```

- Components must never call `invoke()` directly; only `lib/desktop-api` (exported as `desktopApi`).
  `scripts/check-ipc-registration.mjs` fails the build when a wrapper invokes a command that is not
  in the `generate_handler!` block of `src-tauri/src/lib.rs`.
- Responses are parsed as `unknown` and validated with a Zod schema (`z.infer` for the type). Keep
  schemas in the wrapper module, not in the component.
- Tauri commands serialize DTOs with `#[serde(rename_all = "camelCase")]`; domain models stay in
  `crates/domain` and are converted via explicit `From` impls at the command boundary.
- Errors are `AppError` (`src-tauri/src/error.rs`) serialized as `{ code, message, recoverable }`
  with stable codes (`INTERNAL`, `NOT_FOUND`, `VALIDATION`, `PERMISSION_DENIED`, `TIMEOUT`). The
  frontend parses them with `lib/errors/index.ts` + `lib/i18n/errorMessages.ts`. No `unwrap()`,
  `expect()`, or `panic!()` on production paths (AGENTS.md §7).
- `src-tauri/permissions/artifacts.toml` also lists commands under `main-commands`. Tauri 2 allows
  app commands by default unless `AppManifest::commands` opts in (this repo does not), so that list
  is documentation, not enforcement — and it currently drifts from `lib.rs` (103 vs 176 entries).
  Add new commands to it for consistency, but do not assume it gates anything.

## Rust backend layout

`apps/desktop/src-tauri/src` is the only Tauri crate (`alpha_forge_lib`); `crates/*` are library
crates in the same Cargo workspace.

| Area | Where |
| --- | --- |
| App state, DB bootstrap | `app/state.rs` (`AppState` holds the pool, every service, and shared repos), `app/bootstrap.rs` |
| Commands (IPC surface) | `commands/{agent,artifacts,credentials,financial,financial_crud,goose,knowledge_graph,options,plugins,research,settings,system,thesis,workspace}.rs` |
| Agent task runtime | `agent/` (task, executor, orchestrator, events, tools), `crates/agent-core` (supervisor/launch/broker), `crates/agent-worker` (subprocess binary) |
| Artifacts | `artifacts/manager.rs` (window lifecycle), `artifacts/manifest.rs` |
| Documents / PDF / web import | `documents/` |
| Providers | `providers/{ai,market_data,news}`, `crates/provider-core` (incl. SEC EDGAR) |
| Security | `security/{credentials,sandbox,url_policy,validation}.rs` |
| Plugins | `plugins/{loader,registry,permissions}.rs` |
| Goose sidecar | `goose/` (adapter, mcp, recipe, config) |

Services and repositories have co-located test modules named `*_test.rs`, declared with
`#[cfg(test)] mod ..._test;` in the parent `mod.rs` — a new test file is invisible until it is
declared there.

### Database and migrations (non-obvious)

- One SQLite file at `app_data_dir/alpha_forge.db`; WAL + `PRAGMA foreign_keys = ON`, pool of 5.
- Migrations are **not** discovered by scanning `src-tauri/migrations/`. `database/migrations.rs`
  runs a hard-coded, ordered sequence of `include_str!` calls guarded by an `_migrations` ledger
  table (`INSERT INTO _migrations (name)`). Files `0002`–`0006` are legacy and are deliberately not
  applied. A new migration therefore needs both the SQL file **and** a new
  `apply_*` function wired into `database::migrations::run`. A file on disk that the runner never
  references is silently dead — that is how `0022`/`0023` shipped unapplied for two months — so
  `pnpm test:smoke` now fails when a non-legacy migration file is not named in the runner.
- The next free migration number is **0026**. `0024_agent_task_status_constraint` and
  `0025_sentiment_analysis` are both taken and applied; check `ls src-tauri/migrations | tail -3`
  before picking a number. `pnpm test:smoke` asserts the `0001`–`0025` filename sequence is
  contiguous and runner-reachable, so raise that bound in `scripts/smoke-packaged-flows.mjs` with
  any new migration.
- Migrations are append-only after release: never edit an applied migration (AGENTS.md §6).
- Persisted-data changes ripple through migration → row type → domain model → repository → service
  → command → DTO → Zod schema → tests → docs.

### Agent runtime and events

Long work never blocks a command. `create/queue/start_agent_task` return a task id; `TaskExecutor`
runs it on Tokio and emits Tauri events `task:progress`, `task:completed`, `task:failed`,
`task:cancelled` (`agent/events.rs`). The frontend listens in
`features/agent/hooks/useTaskEventStream.ts` and invalidates the React Query cache. Task states:
`queued`, `running`, `waiting_for_input`, `completed`, `failed`, `cancelled`. Untrusted agent
execution belongs in the `alphaforge-agent-worker` subprocess (ADR-0010,
`docs/agent/SUBPROCESS_ARCHITECTURE.md`); it gets an env allowlist, no SQLite handle, no plaintext
keys, and a mediated stdin/stdout protocol.

### Artifacts, plugins, Goose

- An artifact is validated JSON rendered by a pre-registered React component — never agent-authored
  HTML in the main window. Renderer registry: `apps/desktop/src/features/artifacts/renderers/registry.tsx`.
  Windows are opened by `artifacts/manager.rs` at route `/artifact/:artifactId/:artifactType`, which
  is intentionally outside `MainLayout` and has the minimal capability set
  (`capabilities/artifact-window.json`: read one artifact, listen, close). Do not widen it.
- Internal plugins only (no marketplace). Adding one requires a `plugins/<id>/{manifest.json,
  schema.json,src/index.ts}` directory, an entry in the `BUNDLED_PLUGINS` array in
  `plugins/loader.rs` (embedded with `include_str!` at compile time), and a renderer registered in
  the frontend. Manifests declare `permissions: []` and `pnpm test:smoke` enforces that.
- Goose runs as a supervised sidecar with read-only MCP scopes; its output becomes *proposals* that
  require explicit human acceptance (`commands::goose::accept_goose_proposal`). Keep the
  zero-trading boundary.

## Frontend layout

`apps/desktop/src` with the `@/` alias (configured in both `vite.config.ts` and `vitest.config.ts`).

- Routing: `app/router.tsx` — every route is wrapped in a per-feature `FeatureErrorBoundary`; new
  pages go in `pages/<area>/` and are reached through `features/<area>/`.
- Providers: `app/providers.tsx` chains ErrorBoundary → Theme → Locale → React Query. Query defaults
  are in `lib/query-client/QueryClientProvider.tsx` (30 s staleTime, 1 retry).
- State rule: React Query for server/async state, local state for UI, Zustand only for lightweight
  cross-page state (currently not used).
- Every async surface needs initial/loading/success/empty/error/partial/offline states — empty and
  error states are the ones usually skipped and the ones the docs and tests expect.
- i18n: `lib/i18n` with two catalogs, `catalogs/en` and `catalogs/zh-CN` (one module per namespace);
  `catalog-parity.test.ts` checks they expose matching namespaces. Default locale is `zh-CN`. Use
  `useLocale()` / `t()` and add keys to both catalogs. New normative repository documentation stays
  English (AGENTS.md §1.0).
- Money: financial values cross IPC as decimal strings (`rust_decimal`); format with the helpers in
  `features/portfolio/components/helpers.ts`. Client-side transformations have a < 50 ms budget
  (`features/portfolio/benchmarks/portfolioDashboardBenchmark.test.ts`).

## Portfolio domain

`crates/domain/financial.rs` + `services/{holdings,lot,valuation,performance,allocation,snapshot,
net_worth,activity,activity_import,taxonomy}*` + `commands/{financial,financial_crud}.rs`. It is a
hand-ported hardening of Wealthfolio: SQLx only (never Diesel), typed errors only (never Wealthfolio's
unwrap/expect points), and the `F:\dev\wealthfolio` clone is a read-only reference. Research and
financial models stay separate modules linked solely by `investment_theses.portfolio_asset_id` →
`assets.id`. Read `docs/PORTFOLIO_INTEGRATION_PLAN.md` before changing any of it.

## Workflow rules that are enforced socially, not by tooling

- Branch from the latest `origin/main` and target `main` (trunk-based; see `docs/DECISIONS/0012-trunk-based-development.md`). There is no `dev` branch. Never commit to `main` directly.
  Conventional Commits. Do not commit, push, or merge unless explicitly asked (AGENTS.md §14).
- Documentation updates ship in the same PR as the code change — architecture, roadmap, README and
  status docs are never deferred (AGENTS.md §14).
- Report what was actually run; never claim a check passed without running it (AGENTS.md §12).

Key reading: `AGENTS.md`, `docs/ARCHITECTURE.md`, `docs/DATA_MODEL.md`, `docs/AGENT_PROTOCOL.md`,
`docs/ARTIFACT_SYSTEM.md`, `docs/PLUGIN_SPEC.md`, `docs/PORTFOLIO_INTEGRATION_PLAN.md`,
`docs/GIT_WORKFLOW.md`, `docs/MILESTONE_ROADMAP.md`, `docs/agent/SUBPROCESS_ARCHITECTURE.md`.
