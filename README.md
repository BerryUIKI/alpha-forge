<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/header-banner-dark.svg">
    <source media="(prefers-color-scheme: light)" srcset="assets/header-banner-light.svg">
    <img src="assets/header-banner-light.svg" alt="AlphaForge — the cow mark beside the product name in a serif, with the line Open source, local first, no trade execution." width="960">
  </picture>
</p>

<p align="center">
  <strong>Information → Knowledge → Thesis → Decision → Validation → Review → Improvement.</strong><br>
  A desktop-first investment research workspace. It never executes trades.
</p>

<p align="center">
  <a href="https://img.shields.io/badge/License-AGPL_v3-272622?labelColor=7A5F2F&style=flat"><img src="https://img.shields.io/badge/License-AGPL_v3-272622?labelColor=7A5F2F&style=flat" alt="License: AGPL v3"></a>
  <a href="CHANGELOG.md"><img src="https://img.shields.io/badge/version-0.1.0-272622?labelColor=7A5F2F&style=flat" alt="Version 0.1.0"></a>
  <a href="https://tauri.app"><img src="https://img.shields.io/badge/Tauri-2-272622?labelColor=9A7A43&style=flat" alt="Tauri 2"></a>
  <a href="https://www.rust-lang.org"><img src="https://img.shields.io/badge/Rust-272622?labelColor=9A7A43&style=flat" alt="Rust"></a>
  <a href="#contributing"><img src="https://img.shields.io/badge/contributions-welcome-58694C?labelColor=272622&style=flat" alt="Contributions welcome"></a>
</p>

<p align="center">
  <a href="README.md">English</a> ·
  <a href="README-zh_CN.md">简体中文</a> ·
  <a href="README-ja.md">日本語</a> ·
  <a href="README-ko.md">한국어</a> ·
  <a href="README-es.md">Español</a>
</p>

---

## What AlphaForge is

AlphaForge turns raw information into structured investment knowledge and keeps the
record of how a view changed.

You gather material, build theses with evidence and confidence, record decisions, and
check them against what actually happened. The workspace holds the loop together. It is
not a brokerage terminal, it does not execute trades, and it does not let an agent make
or execute an investment decision. You make every one of those calls.

Three things stay true on every screen:

- **Your database is the source of truth.** One local SQLite file on your machine.
- **Agents propose; you decide.** Agents run long work in the background, stream their
  progress, and stop when you tell them to.
- **Nothing leaves without a reason.** The only outbound traffic is a model endpoint you
  configure and an optional update check.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/product-loop-dark.svg">
    <img src="assets/product-loop-light.svg" alt="Seven steps on a ring: information, knowledge, thesis, decision, validation, review, improvement. Thesis is the one brass step." width="720">
  </picture>
</p>

---

## Status

**Version 0.1.0, released 2026-12-13.** The first tagged release. It was gated by a
re-run acceptance record that blocked the tag on two defects; both are fixed and the
evidence is in [`docs/releases/V0.1.0_RELEASE_GATE.md`](docs/releases/V0.1.0_RELEASE_GATE.md).

The macOS build is **unsigned**. Gatekeeper warns on first open and you must allow the
app explicitly. The Windows installer is unsigned unless signing secrets are configured.
The Windows installer was built but not installed or smoke-tested on a Windows host;
only its checksum was verified. These are limits, not footnotes.

| Milestone                                       | State                                         |
| ----------------------------------------------- | --------------------------------------------- |
| Foundation (M0–M1.5)                            | Complete                                      |
| Intelligence (M2–M3)                            | Stabilized                                    |
| Research, thesis, portfolio (M4–M6)             | Complete                                      |
| Extensibility (M7)                              | Complete, within the internal-plugin boundary |
| Local MVP, options, Goose (M8–M10)              | Complete                                      |
| Portfolio hardening and release candidate (M11) | Complete                                      |

Details and evidence: [`docs/MILESTONE_ROADMAP.md`](docs/MILESTONE_ROADMAP.md).

---

## What it does

**Research.** Create a research project, attach documents, web pages, and screenshots,
and let an agent read them on a background task. The task reports progress as it runs
and you can stop it at any point. Results come back as validated structured output, not
a wall of prose.

**Knowledge.** Link entities and relationships into a graph so a claim can point at the
evidence behind it. Notes and journal entries stay attached to the project they belong
to.

**Thesis.** Track an investment thesis with its evidence, confidence, and status.
Evidence can support or contradict the thesis; both directions are recorded. A thesis
links to a portfolio asset, and the research and financial sides stay in separate
modules.

**Decision, validation, review.** Record what you decided and why. Compare the outcome
with the original reasoning. The journal keeps the sequence readable months later.

**Portfolio.** Accounts, holdings, lots, activities, valuations, allocation, performance,
and net worth, with import from Generic and IBKR statement files. Market data refresh is
on demand. There is no live broker connection; that is deferred on purpose.

**Options.** Pricing models, Greeks, contract tables, and strategy building for research
and scenario work. Pricing is a model, not a quote.

**Artifacts.** Long results — comparisons, valuation models, risk dashboards — render in
their own isolated window from validated JSON. Agents cannot author HTML for the main
window.

**Internal plugins.** A fixed, bundled set with declared permissions and pre-registered
renderers. There is no marketplace and no third-party install path.

**Goose sidecar.** A supervised sidecar with read-only MCP scopes. Its output becomes a
proposal that needs your explicit acceptance. The zero-trading boundary is enforced here
too.

**Command line.** `alphaforge` drives the same local database and Rust service layer
without a Tauri runtime. Use `--json` for machine-readable output and `--db` to select
another database. See [`docs/CLI.md`](docs/CLI.md).

---

## Stack

| Layer         | Built with                                                                        |
| ------------- | --------------------------------------------------------------------------------- |
| Desktop shell | Tauri 2                                                                           |
| Backend       | Rust, Tokio, SQLx, SQLite                                                         |
| Frontend      | React 19, TypeScript, Vite                                                        |
| Interface     | Tailwind CSS 4, shadcn/ui, Radix UI, Lucide                                       |
| Models        | OpenAI and Anthropic endpoints through a provider layer; supervised Goose sidecar |
| Quality       | ESLint, Prettier, Vitest, rustfmt, Clippy                                         |

---

## Getting started

### Prerequisites

- Rust stable (MSVC toolchain on Windows)
- Node.js 22 or newer
- pnpm 9 or newer, through Corepack

### Install and run

```bash
corepack pnpm install --frozen-lockfile
```

```bash
pnpm dev          # full desktop app (Tauri, starts Vite on port 5173)
```

```bash
pnpm dev:web      # frontend only in a browser; most IPC calls will fail
```

### Checks

```bash
pnpm lint
```

```bash
pnpm typecheck
```

```bash
pnpm test
```

```bash
cargo clippy --all-targets --all-features -- -D warnings
```

```bash
cargo test --workspace
```

The same commands run in CI (`.github/workflows/quality-gates.yml`). Report what you
ran, not what you assume passed.

### Build a desktop bundle

```bash
pnpm tauri build
```

### Command line

```bash
cargo run -p alphaforge-cli -- workspace list
```

```bash
cargo run -p alphaforge-cli -- provider status
```

---

## Architecture

Three layers with one boundary. React draws and handles interaction, Tauri owns windows
and IPC, and Rust owns the database, the network, credentials, and the agent runtime.
Agents run in a separate worker subprocess with an environment allowlist, no database
handle, and no plaintext keys.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/architecture-dark.svg">
    <img src="assets/architecture-light.svg" alt="Three layers, React then Tauri then Rust, separated by one-pixel rules." width="720">
  </picture>
</p>

Every backend capability crosses five layers in the same change: React component,
`lib/desktop-api` wrapper with Zod validation, `#[tauri::command]`, service, and
repository. `scripts/check-ipc-registration.mjs` fails the build when a wrapper invokes
a command that is not registered.

Full detail: [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md) and
[`docs/DATA_MODEL.md`](docs/DATA_MODEL.md).

---

## Documentation

| Read this                                                                  | For                                            |
| -------------------------------------------------------------------------- | ---------------------------------------------- |
| [`AGENTS.md`](AGENTS.md)                                                   | Engineering rules. Required before any change. |
| [M12 review and verification](docs/milestones/M12_REVIEW.md) | Financial correctness, desktop UX and performance |
| [`docs/PRODUCT.md`](docs/PRODUCT.md)                                       | Positioning and MVP scope                      |
| [`docs/VISION.md`](docs/VISION.md)                                         | Long-term direction                            |
| [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md)                             | System structure and boundaries                |
| [`docs/DATA_MODEL.md`](docs/DATA_MODEL.md)                                 | Entities and relationships                     |
| [`docs/AGENT_PROTOCOL.md`](docs/AGENT_PROTOCOL.md)                         | Task lifecycle and events                      |
| [`docs/agent/README.md`](docs/agent/README.md)                             | Managed subprocess architecture                |
| [`docs/ARTIFACT_SYSTEM.md`](docs/ARTIFACT_SYSTEM.md)                       | Artifact rendering and isolation               |
| [`docs/PLUGIN_SPEC.md`](docs/PLUGIN_SPEC.md)                               | Plugin format and permissions                  |
| [`docs/CLI.md`](docs/CLI.md)                                               | Command reference and exit codes               |
| [`docs/PORTFOLIO_INTEGRATION_PLAN.md`](docs/PORTFOLIO_INTEGRATION_PLAN.md) | Portfolio domain rules                         |
| [`docs/MILESTONE_ROADMAP.md`](docs/MILESTONE_ROADMAP.md)                   | Program state and gates                        |
| [`docs/i18n/README.md`](docs/i18n/README.md)                               | Localization architecture                      |
| [`docs/GIT_WORKFLOW.md`](docs/GIT_WORKFLOW.md)                             | Branch, commit, and PR rules                   |
| [`docs/DECISIONS/`](docs/DECISIONS/)                                       | Architecture decision records                  |

The design language is the **CowBot brand identity system**, adopted at version 1.1.0:
Ink `#272622`, Paper `#F0EEE7`, one brass accent `#C9A66B`, a serif for who and what, a
sans for do and how, and a mono for evidence. Provenance for every copied asset is in
[`assets/brand/README.md`](assets/brand/README.md).

---

## Contributing

`main` is the default branch and the release line, and it is protected. Direct pushes are
blocked. Every change goes through a pull request against `main`, from a branch cut from
the latest `origin/main`. Release tags come from `main`.

Before you write code:

1. Read [`AGENTS.md`](AGENTS.md).
2. Read [`CONTRIBUTING.md`](CONTRIBUTING.md).
3. Check [`docs/GIT_WORKFLOW.md`](docs/GIT_WORKFLOW.md) for branch and commit rules.

Documentation changes ship in the same pull request as the code they describe.
[`CODE_OF_CONDUCT.md`](CODE_OF_CONDUCT.md) applies to every interaction in the project.

---

## Roadmap

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/roadmap-dark.svg">
    <img src="assets/roadmap-light.svg" alt="A timeline from M0 to M11. Every stage through M11 is complete." width="720">
  </picture>
</p>

All six stages through M11 have shipped on `main`. What comes next is tracked in
[`docs/MILESTONE_ROADMAP.md`](docs/MILESTONE_ROADMAP.md) and
[`docs/NEXT_STEPS.md`](docs/NEXT_STEPS.md), not promised here.

---

## Security

- Vulnerability reporting, the threat model, and the permission model: [`SECURITY.md`](SECURITY.md).
- Credentials live in the OS keychain and stay outside the React process.
- Agent execution runs in a subprocess with a narrow environment and a mediated
  stdin/stdout protocol.
- Report a vulnerability through GitHub Security advisories, privately.

---

## Limitations

The honest list. Each of these is deferred deliberately, not forgotten.

1. **No authentication, billing, or licensing.** Deferred from the local MVP.
2. **No cloud backup and no automatic updates.** Backup and export are manual.
3. **No macOS notarization.** The 0.1.0 build is unsigned, and Gatekeeper warns on first open.
4. **AI providers need explicit configuration.** Credentials live in the OS keychain and
   provider use is opt-in.
5. **No live broker synchronization.** Generic and IBKR statement files can be imported;
   direct broker connectivity is deferred.
6. **No RTL interface.** The two shipped locales are `zh-CN` and `en`.
7. **One workspace per database.** Multi-tenant hosting is out of scope for 0.1.x.

---

## License

AlphaForge is licensed under the **GNU Affero General Public License v3.0** (AGPLv3). See
[`LICENSE`](LICENSE).

AGPLv3 keeps the project open: modifications must be shared back, network use triggers
copyleft, and users can always read the source. Commercial use is allowed under the
terms of the licence.

The visual language is adopted from the CowBot brand identity system, which is
Apache-2.0. The CowBot name and artwork belong to the CowBot project.

---

## Acknowledgments

AlphaForge is built on other people's work:

- [Tauri](https://tauri.app) — desktop shell
- [Rust](https://www.rust-lang.org) — backend language
- [React](https://react.dev) — interface library
- [shadcn/ui](https://ui.shadcn.com) — component patterns
- [Radix UI](https://www.radix-ui.com) — accessible primitives
- [Tailwind CSS](https://tailwindcss.com) — styling
- [Lucide](https://lucide.dev) — icons

Third-party attribution and the SBOM are generated with `pnpm attribution:generate` and
committed as [`docs/releases/THIRD_PARTY_NOTICES.md`](docs/releases/THIRD_PARTY_NOTICES.md).

---

<p align="center">
  <sub>Issues: <a href="https://github.com/BerryUIKI/alpha-forge/issues">github.com/BerryUIKI/alpha-forge/issues</a></sub><br>
  <sub>Research workspace, not a brokerage terminal. No trades are executed.</sub>
</p>
