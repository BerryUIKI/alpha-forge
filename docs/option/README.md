# Option Module Documentation

This directory is the canonical, consolidated documentation set for AlphaForge's Option analysis module. Start here before changing Option code.

## Accepted status

M9 is complete through stabilization gate S5. The canonical schema, pricing
core, provider flow, chain and strategy UI, controlled Artifact path, workspace
isolation, and no-trading release boundary are integrated on `main`. The
documents in this directory remain the canonical maintenance reference; their
historical plans do not reactivate completed work. Branch names containing `dev`
below describe the line as it stood while M9 was delivered; that line was folded
into `main` on 2026-11-30 ([ADR-0012](../DECISIONS/0012-trunk-based-development.md)).

## Rebaseline decisions (M9-01)

The Option scope was re-validated against `dev` on 2026-08-17. The approved decisions are recorded in three ADRs:

| ADR                                                                                  | Decision                                                                  | Status   |
| ------------------------------------------------------------------------------------ | ------------------------------------------------------------------------- | -------- |
| [ADR-0005 Option Pricing Models](../DECISIONS/0005-option-pricing-models.md)         | European Black-Scholes only; American and exotic models deferred          | Accepted |
| [ADR-0006 Option Data Providers](../DECISIONS/0006-option-data-providers.md)         | Demo provider in the M9 release; file and live providers deferred         | Accepted |
| [ADR-0007 Option Artifact Isolation](../DECISIONS/0007-option-artifact-isolation.md) | Inline analysis components; no new Artifact renderer or permission for M9 | Accepted |

The current `dev` baseline contains the `option-core` pricing crate
(Black-Scholes pricing, analytical Greeks, IV solver, and strategy payoffs), the
canonical `0014_options_support` migration with focused migration tests, and
Option repositories, services, commands, typed desktop API modules, feature
components, and accepted release-gate evidence.

## Status at consolidation

Documentation and code status are intentionally reported separately.

| Area                                                           | `dev` baseline                                                                  | Integration candidate                    | Interpretation                                                                                                                                                   |
| -------------------------------------------------------------- | ------------------------------------------------------------------------------- | ---------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Product, use cases, architecture, data, and API specifications | Present                                                                         | Present                                  | Documentation baseline is complete but needs implementation-time validation                                                                                      |
| Rust domain models                                             | Present in `crates/domain/src/option.rs`                                        | Extended                                 | Implemented on `dev`                                                                                                                                             |
| SQL schema and runtime registration                            | Historical `0004_options_support.sql` plus canonical `0014_options_support.sql` | Present                                  | Canonical 0014 is registered by the custom runner; historical 0004 remains unchanged                                                                             |
| Repositories                                                   | Present under `database/repositories`                                           | Present                                  | Implemented against the canonical runtime schema; repository CRUD/isolation tests remain incomplete                                                              |
| TypeScript protocol types                                      | Present in `apps/desktop/src/types/option.ts`                                   | Extended                                 | Implemented on `dev`; Option response schemas now parse the command-boundary camelCase contract, including nullable Rust `Option<T>` outputs                     |
| Pricing engine, services, IPC, and UI                          | Present in `dev`                                                                | Present on `integration/option`          | Implemented modules exist; Option IPC naming and registration parity are repaired, while UI reachability gaps keep M9 unaccepted; Option plugins are not present |
| End-to-end Option workflow                                     | Present as partial implementation                                               | Claimed complete by the candidate branch | Not verified end to end; chain-to-contract and persisted-strategy acceptance remains pending                                                                     |

The phrase "candidate branch" refers to `origin/integration/option` at the time of the original consolidation. That branch and the historical `feat/m9-*` feature branches have been folded into `dev` through merged PRs; there is no remaining unmerged Option candidate branch on the remote. A branch name or historical commit message is not acceptance evidence.

PR #95 merged the chain-to-contract view, PR #97 merged validated atomic
strategy persistence, and PR #98 merged the controlled selected-contract
create/read/delete UI without unsupported leg editing. S5 subsequently
re-accepted M9. Historical implementation packages O1 through O6 are defined
in [Integration Plan](INTEGRATION_PLAN.md) and constrained by
[ADR-0005](../DECISIONS/0005-option-pricing-models.md),
[ADR-0006](../DECISIONS/0006-option-data-providers.md), and
[ADR-0007](../DECISIONS/0007-option-artifact-isolation.md).

## Canonical document set

| Document                                                       | Role                                                       | Status                                                                       |
| -------------------------------------------------------------- | ---------------------------------------------------------- | ---------------------------------------------------------------------------- |
| [Product Specification](PRODUCT.md)                            | Product boundary, users, workflows, success metrics        | Consolidated                                                                 |
| [Use Cases](USE_CASES.md)                                      | User journeys and acceptance behavior                      | Consolidated                                                                 |
| [Architecture](ARCHITECTURE.md)                                | Target layers, providers, plugins, security, tests         | Consolidated                                                                 |
| [Data Model](DATA_MODEL.md)                                    | Entities, persistence, validation, repositories            | Consolidated                                                                 |
| [API Specification](API_SPEC.md)                               | Typed IPC contracts and events                             | Consolidated                                                                 |
| [Roadmap](ROADMAP.md)                                          | Seven-phase feature decomposition                          | Consolidated; execution status is governed here and by the milestone roadmap |
| [Implementation Details](IMPLEMENTATION_DETAILS.md)            | Current-code-aware file and interface path                 | New canonical implementation guide                                           |
| [Integration Plan](INTEGRATION_PLAN.md)                        | Audit, sequencing, quality gates, rollout, rollback        | Reconciled from the completed Option planning branch                         |
| [Git Workflow](GIT_WORKFLOW.md)                                | Option-specific branch and PR policy                       | Reconciled from the completed Option planning branch                         |
| [Decision Records](../DECISIONS/0005-option-pricing-models.md) | Approved pricing models, providers, and Artifact isolation | Accepted 2026-08-17                                                          |
| [Milestone Roadmap](../MILESTONE_ROADMAP.md)                   | Program priority and scheduling                            | Program source of truth                                                      |

These ten entries replace references to an unspecified “ten planned documents.” New Option documents should be added only when they have a distinct owner and do not duplicate this set.

## Product guardrails

- The module supports research, education, scenario analysis, and decision records.
- It does not place orders, connect to a brokerage for execution, or make autonomous investment decisions.
- Prices, Greeks, implied volatility, and strategy outcomes are analytical estimates with explicit model and data provenance.
- Live data providers are not enabled until their licensing, credentials, timeout, validation, and failure behavior are approved.
- Option results become structured, traceable research artifacts; they do not bypass the thesis and evidence workflow.

## How a maintenance agent should start

1. Read the [Milestone Roadmap](../MILESTONE_ROADMAP.md) and confirm the active milestone authorizes the proposed Option change.
2. Follow the repository-wide [Delivery Playbook](../milestones/DELIVERY_PLAYBOOK.md).
3. Read the approved Option [Decision Records](../DECISIONS/0005-option-pricing-models.md) before changing calculation, provider, or Artifact code.
4. Use the historical baseline audit in [Integration Plan](INTEGRATION_PLAN.md) as context, then inspect current source and tests.
5. Use [Implementation Details](IMPLEMENTATION_DETAILS.md) to select one vertical slice.
6. Follow the Option [Git Workflow](GIT_WORKFLOW.md) and open a narrowly scoped PR.
7. Update documentation and attach real test evidence; never mark a phase complete from file presence alone.
