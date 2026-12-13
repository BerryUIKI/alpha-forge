# Changelog

All notable changes to AlphaForge (AlphaForge) will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.0] - 2026-12-13

First tagged release. RC-validated by the re-run gate in
[`docs/releases/V0.1.0_RELEASE_GATE.md`](docs/releases/V0.1.0_RELEASE_GATE.md),
which blocked the tag on two defects (`B1`, `B2`), both now fixed.

### Packaging

- macOS Apple Silicon DMG (`AlphaForge_0.1.0_aarch64.dmg`) and Windows x64 NSIS
  installer were built by the `Release Candidate Packaging` workflow on the tag,
  and both are attached to the GitHub release.
- Every artifact ships with `SHA256SUMS.txt` and `THIRD_PARTY_NOTICES.md`.
- The macOS build is **unsigned** (RSK-01): Gatekeeper warns on first open and
  the user must allow it explicitly. The Windows build is unsigned unless signing
  secrets are configured. See [`docs/user/en/installation.md`](docs/user/en/installation.md).
- The Windows installer was built but **not** installed or smoke-tested on a
  Windows host; only its checksum is verified.

### Changed

- **Consolidated onto a single `main` trunk (ADR-0012):**
  - Force-updated `main` to the tip of `dev` and restored it as the repository default branch, then deleted `dev` locally and remotely. `main` and `dev` had diverged on 2026-08-02 into two parallel implementations of the same milestones (including two separate CLI front ends); a merge would have deleted 74 files.
  - Archived the retired `main` line at `f3baf81` as branch and tag `main-legacy-2026-11-30`. It is not a development target.
  - Lifted and immediately restored `main` branch protection for the rewrite; the restored configuration is identical (required CodeQL checks, 1 approval, linear history, admin enforcement).
  - Removed 20 merged historical remote branches and 24 unmerged local branches. Both sets were archived first to `alpha-forge-branches-backup-2026-11-30.bundle` and `alpha-forge-remote-branches-backup-2026-11-30.bundle` outside the repository.
  - Rewrote `docs/GIT_WORKFLOW.md` and `docs/BRANCH_PROTECTION.md` for trunk-based development; updated the branch rules in `AGENTS.md`, `CONTRIBUTING.md`, and `CLAUDE.md`.

### Fixed

- **The release workflow could not produce a macOS package:**
  - `release-candidate.yml` pinned `runs-on: macos-14`, a label that never allocated a runner for this repository. The job was cancelled one second after queueing with zero steps executed and an empty runner name, on the tag push, on two rerun attempts, and on a fresh `workflow_dispatch`. `codeql.yml` uses `macos-latest` and always got a runner, so the label was the variable. Moved to `macos-latest`, which is Apple Silicon and matches the `aarch64-apple-darwin` target (PR #280).
  - The macOS build step then failed at bundling with `failed to import keychain certificate`. It exported `APPLE_SIGNING_IDENTITY`, `APPLE_CERTIFICATE` and `APPLE_CERTIFICATE_PASSWORD` unconditionally; those secrets are not configured, so they arrived as empty strings and Tauri treated their presence as "sign this build". The step immediately above it had already reported _"building unsigned candidate package"_, so the env block contradicted the job's own intent. The variables are now unset when the certificate or identity is empty (PR #281).
  - Both defects were invisible locally: `tauri build` on a developer machine bypasses the workflow entirely, so no gate in §2 or §7 could reach them. They masked each other — until the first was fixed the job never reached `codesign`.
- **A fresh install could not create a thesis, and the Goose proposal flow failed on first query:**
  - `0022_proposals.sql` and `0023_theses_portfolio_asset_link.sql` were committed with their features but never added to `database/migrations.rs`, so no database the runner built contained `proposals` or `investment_theses.portfolio_asset_id`. `ThesisRepository` writes that column in four methods and `ProposalRepository` issues five statements against `proposals`, so both surfaces failed on a clean database. Found by the v0.1.0 gate revalidation (`docs/releases/V0.1.0_RELEASE_GATE.md`, blocker B1).
  - Both migrations are now applied in order after the financial set (`0023` needs `assets` to exist for its foreign key). A database that was hand-patched with either object beforehand is recorded without re-running the DDL rather than failing on `duplicate column name`.
  - Added `schema_gap_migrations_*` tests that run against the schema `migrations::run` actually builds — the existing repository tests construct their own tables, which is why they could not see the gap.
  - `pnpm test:smoke` now fails when a non-legacy migration file on disk is not named in the runner, instead of asserting only that the filenames exist.
- **Release packaging collected no artifacts and still exited 0:** `scripts/package-release.mjs` read `apps/desktop/src-tauri/target/release/bundle`, but this workspace writes to `target/release/bundle`. It now checks both, and exits non-zero when no bundle directory or no artifact is found (PR #275).
- **Sentiment items could not be linked to an instrument from the UI:**
  - `link_sentiment_asset` / `unlink_sentiment_asset` had no front-end caller, so `sentiment_item_assets` was always empty in practice. As a result `get_sentiment_asset_digest` always returned zero and the thesis "Related sentiment" panel never showed anything.
  - Added `SentimentAssetLinks` to the sentiment detail panel: linked instruments render as removable chips labelled by their code (falling back to the id for an archived asset), and a selector offers the active assets that are not linked yet. Linking stays a user action; capture still never writes the join table, and no thesis confidence path is touched (AGENTS.md §15).
  - Replaced the empty-links message, which reused the "select an item on the left" copy, with copy that describes the actual state.

### Added

- **Local sentiment models can be installed from the app:**
  - Added `install_local_model`, which downloads and verifies the files `alphaforge-agent-worker` needs for one language. Previously `model_download_service` existed but had no caller: a packaged build shipped no model and there was no way for a user to obtain one, so local scoring could never turn on.
  - Added `services/local_model_service.rs`, which decides what a language needs, whether it is already present, and what to do about the checkpoint that cannot be downloaded at all. A complete, digest-verified install performs no request, so pressing the button twice does not re-fetch 83 MB.
  - The pinned specification moved to `crates/sentiment-models`, a data-only crate read by both the host and the worker. It could not stay in `agent-worker`: that crate is a binary linking ONNX Runtime, and a host dependency on it would pull ONNX Runtime into Tauri, which ADR-0010 forbids. A second copy in the host would have let the installer fetch one file while the worker loaded another.
  - The Chinese checkpoint is refused with a validation error naming `scripts/export-sentiment-onnx.py` rather than issuing a request that would 404. `get_local_model_status` now reports which missing languages are installable, so Settings never offers a download button that cannot succeed.
  - The tokenizer is fetched, verified against the published digest, and then converted locally to the tokenizers 2.0 form the worker's reader accepts, with `padding` cleared. Doing it at install time means a bad download fails while the user is looking at the button rather than on the first item they score.
  - `LocalModelSettings` gained the install button with pending, success, failure, and already-installed states; the four new strings are in both `en` and `zh-CN`.
  - The tokenizer digests in the manifest are now digests of the files Hugging Face publishes, so both pins are reproducible with the same `curl -L <url> | sha256sum` the ONNX pin already used. The previous values did not match any reproducible form of the upstream file and were read by nothing, so no installed model was affected.

- **Local (on-device) sentiment scoring:**
  - Added a `sentiment` mode to `alphaforge-agent-worker` that runs ONNX inference in the supervised subprocess, per ADR-0010; ONNX Runtime is linked into the worker, never into Tauri.
  - Added `sentiment.request` / `sentiment.response` / `sentiment.error` to the worker protocol, with bidirectional validation: the host may only answer with a response whose `requestId` it actually sent.
  - Added `LocalSentimentProvider` on the host side, which keeps one worker alive across a capture run (loading the model once, not per item) and reports a per-item failure instead of failing the run.
  - Added `FallbackSentimentProvider`: local when a model exists for the item's language, the LLM engine otherwise or when the local engine fails.
  - Uses `ort` 2.0 (MIT OR Apache-2.0). `candle-transformers` was rejected because it has no sequence-classification head; `ProsusAI/finbert` was already rejected as CC BY-NC-SA.
  - The two checkpoints order their labels differently (`[negative, neutral, positive]` vs `[positive, neutral, negative]`); the manifest declares each and the engine remaps to a canonical order, with a test asserting the orders differ.
  - Stored confidence is capped at 90: a headline classifier returning p≈1.0 is a ranking signal, not calibration, and the rationale keeps the raw probability.
- **Local model delivery:**
  - Added `model_download_service`, which downloads models on first use with a mandatory SHA-256, a 512 MB streaming cap, HTTPS-only policy, and a partial file that is deleted on digest mismatch rather than handed to the runtime.
  - Added `get_local_model_status` and a Settings panel reporting whether scoring happens on this machine, which languages have a model, and where models live.
  - The worker binary is now staged into `binaries/` with the target-triple suffix and bundled via `externalBin`; previously it was never shipped, so the supervised subprocess could not start in a packaged build.
- **Thesis ↔ sentiment cross-link:**
  - Added `get_sentiment_asset_digest`, which returns counts of undismissed sentiment items linked to one instrument. It carries no score, so the thesis surface cannot derive a confidence change from it.
  - The thesis detail page now shows a "Related sentiment" panel (counts, the last 7 days' new items, unscored items, last retrieval time) and links into `/sentiment?assetId=…`.
  - The sentiment page honours that `?assetId=` deep link with a visible, removable instrument filter and an empty state specific to the filter.
  - `SentimentService::asset_digest` is the only sentiment read the thesis surface performs; the panel has no control that writes `investment_theses.confidence` (AGENTS.md §15).
- **Sentiment capture from real RSS/Atom feeds:**
  - Added `RssNewsProvider`, which captures from user-configured feed URLs and takes precedence over the offline fixture corpus when at least one feed is set.
  - Added `fetch_text_resource` in `documents/web_import.rs` so feed fetching reuses the existing SSRF policy (HTTPS only, public host, 5 MB cap, bounded redirects) instead of duplicating it; `fetch_web_page` now delegates to it with unchanged behaviour.
  - Added `news_feed_service` and the `list_news_feeds` / `save_news_feeds` / `get_news_provider_status` commands, plus a "Sentiment sources" section in Settings that shows the active source.
  - Feed URLs are validated at write time, capped at 20, and de-duplicated; they are stored in the existing settings key-value table, so no new migration was needed.
  - Parsing uses `quick-xml`, already present transitively via `tauri-utils -> plist`; no new crate was added.
- **Sentiment / Narrative Analysis (舆情分析 — Phase 1):**
  - Added `apps/desktop/src/pages/sentiment`, a dedicated surface with summary cards (total / positive / negative / neutral / unscored / new today), a filterable item list, and a detail panel showing provenance, every score with its rationale, and linked instruments.
  - Added migration `0025_sentiment_analysis` with `sentiment_items` (unique `content_hash` per workspace for de-duplication), `sentiment_scores` (one row per item and engine, so LLM and local verdicts coexist), and `sentiment_item_assets`.
  - Added two independent provider traits. `NewsProvider` (capture) ships a deterministic bilingual fixture provider so the pipeline works offline; real news sources implement the same trait. `SentimentProvider` (judgement) ships an LLM adapter over the OpenAI Responses API with a strict JSON schema.
  - Added `SentimentService`, which orchestrates fetch → normalise → SHA-256 de-duplication → persist → score, and keeps capture working when scoring fails.
  - Added ten IPC commands plus Zod-validated `desktop-api/sentiment.ts`; all 189 commands are now registration-parity verified.
  - Added `docs/SENTIMENT_ANALYSIS.md` documenting the provider contracts and the model licensing analysis (ProsusAI/finbert rejected as non-commercial; Apache-2.0 Apache-2.0 replacements selected for Phase 2 local inference).
  - Sentiment scores never modify an investment thesis automatically; linking items to instruments and changing thesis confidence remain explicit user actions.

### Changed

- Extended the packaged smoke harness migration assertion from `0001–0023` to `0001–0025`, fixing a pre-existing gap left by migration `0024`.
- **AlphaForge CLI (`alphaforge`):**
  - Added `apps/cli`, a headless terminal front end that reuses the desktop Rust library, SQLite database, migrations, services, OS-keychain credential adapter, and agent task executor without starting a Tauri runtime.
  - Added `workspace list/create`, `task list/create/start/cancel`, `provider status/set-key/clear-key` (hidden input), and `artifact list` commands with human-readable and `--json` output, `--db` database selection, and dedicated exit codes for failed or cancelled tasks.
  - Added the `TaskEventEmitter` boundary so the desktop `TaskExecutor` forwards events to Tauri windows while the CLI forwards them to the terminal through one shared execution path.
  - Added `ArtifactRepository::list_all` and `ArtifactService::list_all_artifacts` for unscoped artifact inspection.
  - Added unit and integration tests and [`docs/CLI.md`](docs/CLI.md).
- **Demo Data Orchestration & First-Run Onboarding Wizard (模拟演示数据与初始引导向导):**
  - Implemented `demoData.ts` providing institutional-grade seed data: Workspace ("AI & Semiconductor Alpha"), Knowledge Graph entities & linkages, investment theses with empirical evidence, prime brokerage financial account, portfolio assets (NVDA, AAPL, MSFT, TSM), cash deposits and lot activities, 30 days of historical daily OHLC/volume price quotes, asset taxonomy, and 70/30 target asset allocation with rebalancing drift bands.
  - Implemented `OnboardingWizardModal` automatically displaying on initial launch when 0 workspaces exist, offering a dual-path choice: 1-click loading the full institutional demo dataset or creating a custom workspace.
  - Added permanent on-demand "Demo Data Management" section to `SettingsPage` enabling demo data re-seeding at any time with TanStack Query cache invalidation and active workspace switching.
  - Added comprehensive unit tests for `OnboardingWizardModal` and `SettingsPage` demo data integration, verifying 100% locale catalog parity.
- **Thesis & Agent Deep Research Loop (投资研究与 Agent 深度联动闭环 - Direction 3):**
  - Integrated direct Agent investigation dispatch from `ThesisDetail` (`handleLaunchAgentResearch`), enabling 1-click background evidence harvesting and thesis falsification search.
  - Implemented automated evidence harvesting from Goose Shadow Analysis (`onComplete` -> `handleHarvestShadowEvidence`), persisting structured supporting and contradicting facts directly into `thesis_evidence`.
  - Added user feedback notices and confirmation banners for agent research loop lifecycle events.
  - Added 100% parity localized keys (`agentResearchLoop*`, `launchAgentEvidenceTask`, `evidenceHarvestSuccess`) across `zh-CN` and `en`.
- **Asset Taxonomies & Allocation Targets (资产分类体系与配置目标体系 - Category 11):**
  - Integrated Category 11 domain functionality with TanStack Query hooks in `useFinancialData`: `useListTaxonomies`, `useCreateTaxonomy`, `useListTaxonomyCategories`, `useCreateTaxonomyCategory`, `useListAllocationTargets`, `useCreateAllocationTarget`, `useListAllocationWeights`, `useAddAllocationWeight`.
  - Created `TaxonomyAllocationPanel` mounted in `PortfolioDashboard` displaying multi-dimensional taxonomy hierarchies, model allocation targets, and rebalancing drift bands.
  - Added target vs actual holding weight comparison with real-time drift compliance indicators (`withinDriftStatus` vs `outOfDriftStatus`) and rebalancing action guidance.
  - Added 100% parity localized strings for all taxonomy and allocation target workflows across `zh-CN` and `en`.
- **Market Quotes Dashboard (行情看板):**
  - Added standalone top-level route `/quotes` accessible via the Left Sidebar navigation under Tools.
  - Implemented real-time and historical asset quote tracking cards displaying latest price, day changes, and thesis linkage.
  - Added on-demand single asset quote refreshing and bulk active assets market data refresh (`useRefreshAllActiveQuotes`, `useRefreshAssetQuote`).
  - Added historical quote inspection table per active asset with full date, OHLC, volume, and data source breakdown.
  - Added visual price trend area chart (`AreaChart` with gradient fill, OHLC/volume tooltip, and high/low/average period metrics) with seamless Chart/Table view toggle.
  - Added multi-period timeframe filtering (`1W`, `1M`, `3M`, `1Y`, `ALL`) and technical indicators overlay (20-day Simple Moving Average, OHLC view mode).
  - Added localized navigation and content strings with 100% parity across `zh-CN` and `en`.
- **Investment & Decision Journal Timeline (决策与投资日志):**
  - Differentiated `/journal` into a dedicated chronological decision timeline capturing thesis lifecycle changes, research project activity, and background agent tasks.
  - Added category filtering (`all`, `theses`, `research`, `tasks`), confidence progression markers, and validation outcome badges.

### Fixed

- **Fresh-database agent task creation:**
  - Added migration `0024_agent_task_status_constraint`, which rebuilds `agent_tasks` with the full domain status set. The base schema's CHECK constraint excluded `created`, so inserts through `AgentTaskRepository` failed on databases created by the current migration runner.
  - The repair preserves existing tasks and their `agent_task_events` history and is idempotent for databases already upgraded through the legacy `0003` migration.
- **Demo Data DB Constraint Compliance & Diagnostics (演示数据约束与诊断增强):**
  - Resolved SQLite foreign key constraint failure in thesis evidence creation by embedding source citations into evidence text and omitting invalid non-UUID `source_id` references.
  - Aligned allocation target creation parameters with schema CHECK constraints (`trigger_type: 'threshold'`, `rebalance_goal: 'nearest_band'`) and set category assignment weight to 10000 basis points (100.00%).
  - Enhanced error diagnostics in both `OnboardingWizardModal` and `SettingsPage` to report precise underlying error messages.
- **GUI Placeholder & Parity Hardening:**
  - Synchronized Knowledge Graph TanStack Query keys between `KnowledgePage` and `useKnowledgeGraph`, resolving cache desynchronization.
  - Enabled entity creation in `KnowledgeGraphPanel` empty state.
  - Ensured `ArtifactWindowPage` persists artifact closure to backend SQLite via `desktopApi.artifacts.closeArtifact`.
  - Replaced hardcoded static emerald pulse in `LeftSidebar` and `RightSidebar` with dynamic `useAgentGlobalStatus()` indicators.
  - Wired live query invalidation and spinning indicator to `MarketPulseBar` refresh button.
  - Implemented automatic hash scrolling for navigation in `SettingsLayout`.
  - Modernized `WindowTitleBar` edit actions with `navigator.clipboard` integration.
  - Eliminated dead `window.alert` branches in `PortfolioDashboard` and wired comprehensive query cache invalidation on refresh.
  - Added user feedback banners on thesis status transitions and artifact launch failures.
  - Provided descriptive disabled state tooltips in `QuickActions` and `OptionStrategyPanel`.
  - Replaced placeholder calculations in `StrategyBuilder` with genuine multi-leg break-even analysis.
  - Connected `StatusBar` to `useSystemHealth` for real-time SQLite database health monitoring and localized operational indicators.
  - Linked `SecFilingFeed` dynamically to active portfolio assets and workspace investment theses with interactive ticker pill selection.
  - Replaced native browser dialogs (`window.confirm`) with accessible in-app `ConfirmDialog` modal components across `ArtifactsPage`, `OptionContractTable`, and `OptionStrategyPanel` with keyboard focus trap and escape handling.
  - Computed real unrealized P&L dollar values and percentage returns from holdings summaries in `OverviewTab` and individual top holdings.
  - Mounted previously orphaned `StrategyBuilder` component on `OptionsPage` for multi-leg payoff simulation and break-even calculations.
  - Integrated `ShadowAnalysis` component into `ThesisDetail` for AI shadow-mode validation and hypothesis stress-testing.
  - Added descriptive `disabledReason` tooltips to disabled navigation and palette actions in `WindowTitleBar`.
  - Replaced placeholder modules (`startup.ts`, `formatting/index.ts`, `validation/index.ts`, `types/index.ts`) with production runtime diagnostics, formatting utilities, schema re-exports, and shared domain models.

## [0.1.0-rc.1] - 2026-10-03

### Added

- **Milestone M11 Portfolio Release Candidate:**
  - Automated release packaging pipeline (`scripts/package-release.mjs`, `scripts/generate-attribution.mjs`, `scripts/smoke-packaged-flows.mjs`).
  - Third-party licensing & SBOM attribution documentation (`docs/releases/THIRD_PARTY_NOTICES.md`).
  - Cross-platform packaged smoke verification suite (`docs/releases/M11_PACKAGED_SMOKE_EVIDENCE.md`).
  - Formal Release Candidate Acceptance Gate (`docs/releases/M11_RELEASE_ACCEPTANCE.md`).
- **Milestone M10 Goose Agent Integration:** Supervised sidecar runtime with read-only MCP scopes, shadow analysis, proposal workflows, and strict zero-trading enforcement.
- **Milestone M9 Options Analytics:** Black-Scholes pricing models, Greeks calculation, implied volatility solver, and interactive strategy payoff diagrams.
- **Milestone M6 & M11 Financial Portfolio Capabilities:** Multi-account tracking, lot-level cost basis engine, transaction activities, Generic & IBKR statement CSV importing, valuation snapshots, and asset allocation constraint checks.
- **Thesis-Asset Linkage:** Bidirectional relational linkage between investment theses and portfolio assets (`theses.portfolio_asset_id` → `financial_assets.id`).
- **Performance Benchmarks:** Criterion benchmark suite covering 9 portfolio scale workloads and frontend sub-50ms transformation budgets (`docs/portfolio/PERFORMANCE_BASELINE.md`).

### Changed

- Retired 12 deprecated legacy portfolio commands in favor of canonical SQLx services, achieving 100% IPC registration parity (176 commands).
- Optimized allocation constraint queries from N+1 database queries to a single batched query (-19.6% execution time).
- Enhanced large CSV statement import resilience with chunked Tokio yields and 10,000-row batch safety limits.

### Fixed

- Eliminated 5 production panic points (`.unwrap()`) in `ActivityService` lot creation and disposal, replacing them with typed `AppError::Validation`.
- Closed and verified legacy portfolio deprecation issues #194 through #198 with full audit evidence.

## [0.1.0-dev.1] - 2026-07-31

> Historical note: this entry was originally written as `[0.1.0]` for the M0/M1
> project skeleton. That version number was never tagged and its contents were
> superseded by the `[0.1.0] - 2026-12-13` release below, so the entry is renamed
> to keep one `0.1.0` in this file. The `0.1.0-rc.1` entry that follows was the
> M11 candidate, also never tagged.

### Added

- Initial project structure with pnpm + Cargo workspaces
- Tauri 2 desktop application shell
- React 19 + TypeScript + Vite 6 foundation
- SQLite migration system with SQLx
- IPC communication layer (12 commands: 4 active, 8 stubs)
- Rust module structure with AppError and AppState
- Comprehensive documentation suite
  - AGENTS.md - Agent coding standards (733 lines)
  - docs/ARCHITECTURE.md - System architecture
  - docs/SYSTEM_DESIGN.md - Nine subsystems
  - docs/DATA_MODEL.md - Entity relationships
  - docs/AGENT_PROTOCOL.md - Task lifecycle
  - docs/ARTIFACT_SYSTEM.md - Plugin rendering
  - docs/PLUGIN_SPEC.md - Plugin framework
  - docs/SECURITY.md - Security model
  - docs/UI_GUIDELINES.md - Design system
  - docs/DEVELOPMENT.md - Development guide
  - docs/ROADMAP.md - 12-phase technical roadmap
  - docs/MILESTONE_ROADMAP.md - Product milestones
  - docs/GIT_WORKFLOW.md - Git workflow
  - docs/PROJECT_BOOTSTRAP.md - Initialization plan
  - docs/PRODUCT.md - Product positioning
  - docs/VISION.md - Long-term vision
- Architecture Decision Records
  - ADR-0001: Initial Technology Stack
  - ADR-0002: Tauri over Electron
  - ADR-0003: Local-First Architecture
- Multilingual README (English, Chinese)
- GitHub PR template
- TypeScript strict mode enabled
- ESLint + Prettier + Vitest configured
- Vitest test framework setup

### Technical Foundation

- Desktop Shell: Tauri 2
- Backend: Rust, Tokio, SQLx, SQLite
- Frontend: React 19, TypeScript, Vite 6
- UI: Tailwind CSS 4, shadcn/ui, Radix UI, Lucide
- Quality: ESLint, Prettier, Vitest, Rustfmt, Clippy

### Project Status

- Phase 0 (Project Foundation): ✅ Complete
- Phase 1 (Desktop Runtime Foundation): ✅ Complete
- Phase 1.5 (Application Foundation): 🚧 In Progress

## [0.0.1] - 2026-07-25

### Added

- Repository initialization
- Basic documentation structure
- Git workflow configuration

---

## Version History

| Version     | Date       | Milestone                                                                |
| ----------- | ---------- | ------------------------------------------------------------------------ |
| 0.1.0       | 2026-12-13 | M0–M11, sentiment subsystem, `alphaforge` CLI — **first tagged release** |
| 0.1.0-rc.1  | 2026-10-03 | M11 candidate (never tagged)                                             |
| 0.1.0-dev.1 | 2026-07-31 | M0 & M1 project skeleton                                                 |
| 0.0.1       | 2026-07-25 | Repository Init                                                          |

---

For more details on planned milestones, see [MILESTONE_ROADMAP.md](docs/MILESTONE_ROADMAP.md).
