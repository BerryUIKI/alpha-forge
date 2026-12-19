# Architecture

## System Overview

```text
┌────────────────────────────────────────────┐
│                  Tauri 2                    │
│  ┌──────────┐           ┌───────────────┐  │
│  │  React   │◄─────────►│     Rust      │  │
│  │  (UI)    │   IPC     │  (Backend)    │  │
│  └──────────┘           └───────────────┘  │
│                              │              │
│                          ┌───┴───┐          │
│                          │ SQLite │          │
│                          └───────┘          │
└────────────────────────────────────────────┘
```

## Boundary Rules

### React + TypeScript (Presentation Layer)

**Owns:**

- Pages, components, interaction, frontend state
- Forms, charts, artifact rendering
- Loading, empty, partial, offline, and error states
- Client-side validation
- Calling the `desktopApi` layer

**Must NOT:**

- Access SQLite directly
- Read arbitrary system files
- Read plaintext API keys
- Invoke shell commands
- Bypass the unified IPC layer (`desktopApi`)

### Rust (Local Capability Layer)

**Owns:**

- Agent runtime (`src/agent/`)
- SQLite access (`src/database/`)
- Filesystem access
- Network requests (`src/providers/`)
- Credentials (`src/security/`)
- Background tasks
- Cancellation
- Document and PDF processing
- Plugin registration (`src/plugins/`)
- Artifact window creation (`src/artifacts/`)
- Permission enforcement
- Structured logging (`src/telemetry/`)

**Must NOT:**

- Build large HTML strings
- Own page layout
- Own React state
- Own pure presentation logic

### Tauri (Desktop Runtime)

**Owns:**

- Desktop windows (`src/windows/`)
- React–Rust communication (IPC)
- Permission boundaries (`capabilities/`)
- Operating system integration
- Temporary Artifact WebViews
- Menus and keyboard shortcuts
- Application lifecycle
- Update and release infrastructure

### Command-line front end (`apps/cli`)

The `alphaforge` CLI is a second front end over the same Rust capability layer.
It is not a separate backend and it is not an IPC client:

- It links the `alpha-forge` library crate and calls the same repositories,
  services, migrations, credential adapter, and agent executor.
- It opens the desktop database through `database::connection` and
  `database::migrations`; it never issues SQL or applies a migration itself.
- It runs without a Tauri runtime. `TaskExecutor` emits lifecycle events through
  `TaskEventEmitter`; the desktop implements it with `AppHandle`, while the CLI
  implements it with a channel that prints progress.
- It exposes workspace, task, provider-credential, and artifact inspection
  commands only. Artifact generation and window management stay in the desktop
  app.
- It preserves the no-trading and human-decision boundaries: starting a task
  produces research output, not an order or an autonomous decision.

See [`docs/CLI.md`](CLI.md) for the command reference.

## Directory Structure (Actual)

```
alpha-forge/
├── apps/desktop/                 Tauri 2 desktop application
│   ├── src/                      React frontend
│   │   ├── app/                  App entry, router, providers
│   │   ├── pages/                React route pages
│   │   ├── components/           Layout, navigation, feedback, common
│   │   ├── features/             Feature modules
│   │   ├── lib/desktop-api/      Unified IPC layer
│   │   ├── hooks/                React hooks
│   │   ├── stores/               Frontend state stores
│   │   ├── assets/brand/         Approved brand logo files (copied, not fetched)
│   │   ├── styles/               Tailwind CSS 4 globals + brand-tokens.css
│   │   └── types/                Shared TypeScript types
│   ├── src-tauri/                Rust backend
│   │   ├── src/
│   │   │   ├── app/              AppState, bootstrap
│   │   │   ├── commands/         Tauri command modules
│   │   │   ├── agent/            Agent runtime and execution
│   │   │   ├── database/         SQLx pool, migrations
│   │   │   ├── security/         Credentials, sandbox, validation
│   │   │   ├── windows/          Main + artifact window management
│   │   │   ├── config/           App configuration
│   │   │   ├── telemetry/        Tracing/logging setup
│   │   │   └── error.rs          AppError enum
│   │   ├── capabilities/         Tauri permission files
│   │   └── migrations/           SQL migration files
│   ├── index.html
│   ├── package.json
│   ├── tsconfig.json
│   └── vite.config.ts
├── apps/cli/                     Headless terminal front end (`alphaforge`)
├── crates/                       Rust workspace crates
│   ├── domain/                   Core domain models
│   ├── agent-core/               Agent execution engine
│   ├── artifact-core/            Artifact lifecycle
│   ├── provider-core/            Provider adapters
│   ├── sentiment-models/         Local sentiment checkpoint manifest (shared by host and worker)
│   └── shared/                   Error codes, shared utilities
├── packages/                     TypeScript workspace packages
│   ├── ui/                       Shared UI components
│   ├── schemas/                  Zod validation schemas
│   ├── artifact-sdk/             Artifact plugin SDK
│   ├── financial-components/     Finance-specific components
│   ├── shared-types/             Shared TypeScript types
│   └── config/                   Configuration constants
├── plugins/                      Internal artifact plugins
│   ├── company-comparison/
│   ├── valuation-model/
│   ├── portfolio-risk/
│   ├── industry-map/
│   └── timeline/
├── docs/                         Documentation
├── scripts/                      Build and dev scripts
├── tests/                        Integration and E2E tests
└── Root configs                  .editorconfig, .gitignore, etc.
```

## IPC Communication Flow

```text
React Component
  → desktopApi.settings.healthCheck()
    → invoke("health_check")
      → Rust #[tauri::command] fn health_check()
        → Result<"ok", AppError>
          → JSON response
            → React receives "ok"
```

All IPC goes through the `src/lib/desktop-api/` layer. Components never call `invoke()` directly.

Command-boundary DTOs use explicit `camelCase` serialization (`#[serde(rename_all = "camelCase")]`) while internal Rust domain models retain `snake_case`. The `desktop-api/` TypeScript wrappers parse and validate all responses with strict Zod schemas. Static 1:1 IPC registration parity between frontend `invoke` calls and Rust `lib.rs` handlers is verified via `scripts/check-ipc-registration.mjs`.

## Agent Task Execution & Event Streaming

The current production path executes provider requests in background Tokio tasks
inside the Tauri Rust process. ADR-0010 accepts a staged migration to managed
worker subprocesses for long-running, tool-using, and third-party Agent workloads.
Until that roadmap is implemented and accepted, process isolation must not be
reported as complete for the generic Agent runtime.

```text
React (AgentPanel)
  → useRunAgentTask / useCreateAgentTask
    → desktopApi.agent.createAgentTask() & startAgentTask()
      → Rust TaskExecutor background Tokio task
        → Emits Tauri events (task:progress, task:completed, task:failed, task:cancelled)
          → React useTaskEventStream (real-time 20-message stream + TanStack Query invalidation)
          → Persisted in agent_task_events SQLite table
          → Structured ResearchCompletion parsed via Zod & rendered in ResearchResultCard
```

- **Startup Race Protection**: Rust records readiness in a managed `AppReadiness` state and emits `app:ready` / `app:init-failed`. `useAppReady` subscribes to the events and also reads `get_app_status`, so panels mounted after startup still receive the correct state; listener failure and prolonged initialization surface explicit states. Commands are gated on readiness.
- **Headless Execution**: `TaskExecutor` receives a `TaskEventEmitter`. The desktop forwards events to Tauri windows; the `alphaforge` CLI forwards the same events to the terminal. Execution, persistence, timeout, and cancellation logic stay shared. See [`docs/CLI.md`](CLI.md).
- **Failure Context**: Exact failure payloads are surfaced to users in `AgentPanel` with complete EN/ZH-CN i18n.
- **Target Worker Boundary**: Rust will supervise ephemeral Agent workers while
  retaining provider credentials, network calls, tools, SQLite, domain writes,
  budgets, and audit state in the trusted host. See
  [`docs/agent/README.md`](agent/README.md).

## Current IPC Command Families

The application registers command families for system/settings, credentials, workspaces, Agent tasks, research, theses, knowledge graph, portfolio, financial management, market data, Artifacts, internal plugins, Options, Goose scaffolding, and sentiment analysis. Registration parity is checked by `scripts/check-ipc-registration.mjs`.

### M12 read paths

The main window uses three bounded or scoped read commands through desktopApi. The explicit main-window allowlist covers these commands. Artifact windows retain their existing read-only capability. None of these reads needs a path, network access, a provider token or arbitrary SQL.

- `search_workspace` binds the active workspace and trimmed query to six fixed SQLite projections. Document and report access joins through the owning project. The result contains up to 20 rows per group, match counts and failed sources.
- `list_active_quote_summaries` takes no parameters. It selects two distinct daily observations per active asset. The selected instrument keeps its full history query.
- `get_portfolio_overview` accepts an ISO date validated by Rust. It follows the global account scope in ADR-0008. It returns converted holdings and the names of excluded accounts for explicit partial coverage.

The Agent panel remounts on workspace changes. Progress updates the bounded message buffer. Terminal notifications reconcile task details, events and lists. Polling recovers missed notifications. The router defers Quotes, Portfolio, Options, Settings and the isolated Artifact page. See [M12 verification](milestones/M12_REVIEW.md).

Current integration status:

- **Agent Runtime (S1 Complete)**: End-to-end task creation, background execution, real-time event streaming, cancellation, failure surfacing, and structured research output rendering are fully accepted.
- **IPC Normalization (S2 Complete)**: 100% of command families (`Workspace`, `Settings`, `Credentials`, `System`, `Options`, `Agent`, `Artifacts`, `Plugins`, `Research`, `Thesis`, `KnowledgeGraph`, `Portfolio`, `Financial`) are normalized to `camelCase` DTOs with strict runtime Zod schema validation and checked serialization fixtures.
- **Research, Thesis, Knowledge Graph (S4 Complete)**: Functional UI surfaces connected to SQLx persistence with URL context authority, provenance tracking, and full state coverage.
- **Financial & Portfolio Engine (Phases 1-4 Complete)**: Ported core financial models from Wealthfolio onto SQLx (`platforms`, `accounts`, `assets`, `quotes`, `activities`, `lots`, `lot_disposals`, `snapshots`, `valuations`, `taxonomies`). Features full FIFO lot accounting, deterministic synthetic & provider market-data quoting (`MarketDataService`), broker CSV / IBKR statement import (`ActivityImportService`), and bidirectional research linking (`investment_theses.portfolio_asset_id` → `assets.id`).
- **Options (S5 Complete)**: Option chain acquisition, contract selection, strategy building, persistence, Greeks/pricing calculations, and no-trading boundary enforcement are fully verified.
- **Artifacts & Plugins (S3 Complete)**: Isolated Artifact-window route, least-privilege capability boundary (`capabilities/artifact-window.json`), disabled plugin enforcement, and predefined safe React renderers are fully verified.
- **Sentiment / Narrative Analysis (operational)**: Capture → de-duplicate → score → review pipeline, plus a thesis cross-link and per-item instrument links. Two provider traits keep the data source and the scoring engine independent: `NewsProvider` (configured RSS/Atom feeds, plus a deterministic fixture provider used by tests) and `SentimentProvider` (an LLM adapter over the OpenAI Responses API, and a local ONNX adapter that runs in the managed worker). The local model is downloaded on first use, pinned by SHA-256, and scored in `alphaforge-agent-worker` so ONNX Runtime never enters the Tauri process (ADR-0010). Scores carry a mandatory rationale and a capped confidence and never modify a thesis automatically. See [`SENTIMENT_ANALYSIS.md`](SENTIMENT_ANALYSIS.md).
- **Release Readiness (S6 Complete)**: Full 6-stage stabilization program (S0-S6) accepted; 100% IPC parity, 0 typecheck errors, clean lint, fmt, clippy, vitest suite, and Rust workspace test suite. The command count has grown since through M11 and the sentiment work; the parity script is the authoritative check, not this sentence.
- **Managed Agent Workers (AW0-AW7 complete)**: ADR-0010's generic worker runtime is
  implemented in `crates/agent-core` (protocol, manifest, launch, supervisor,
  brokers) and `crates/agent-worker` (the `alphaforge-agent-worker` binary), and is
  the execution path for local sentiment scoring. Goose keeps its specialized
  sidecar policy and will converge on the common lifecycle where doing so does not
  weaken its controls.

## Database

- **Engine**: SQLite via SQLx
- **Migrations**: SQL files under `apps/desktop/src-tauri/migrations/`, applied by the custom runner in `database/migrations.rs`
- **Current domains**: settings, workspaces, Agent tasks/events, Artifacts, research, theses, knowledge graph, portfolio, internal plugins, Options, and sentiment
- **Pragmas**: WAL mode, foreign keys enabled
- **Schema reference**: See `DATA_MODEL.md`; verify it against migrations when changing persisted data

## Security

- API keys: Stored through the OS keychain under canonical `openai.api_key`; plaintext secrets never cross into React
- Artifact windows: Minimal permissions (`capabilities/artifact-window.json`)
- Main window: Controlled permissions (`capabilities/main-window.json`)
- Input validation: Strict Zod parsing on frontend IPC boundaries and Serde/Domain validation in Rust
