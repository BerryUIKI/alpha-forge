# M12 review remediation

[Tracker #305](https://github.com/BerryUIKI/alpha-forge/issues/305) · Baseline `fe11153` · P0 (#285–#289) complete; P1/P2 (#290–#304) implemented with regression coverage and verification below.

## P0 scope

| Issue | Behavior and regression coverage |
| --- | --- |
| #285 | Derive daily flows from posted activities. Opening value already includes opening flows. Test flat balances, withdrawals, pending deposits, matched transfers, sparse dates, and repeated calculations. |
| #286 | Reconstruct open quantities and basis by reversing later FIFO reductions. Only disposals through the requested day contribute realized gains. Test repeated historical holdings reads following partial and full lot sales. |
| #287 | Convert positions and cash into account currency before display conversion. Reconcile account valuations with the overview, including shared assets and global weights. |
| #288 | Expose accounts without usable rates and retry the portfolio section independently. Show cost estimates separately from observed zero prices. Identify carried prices by instrument and date without assuming a trading calendar. |
| #289 | Use the two latest distinct quote dates. Break same-day ties by descending creation time and identifier. Preserve ascending history. A zero previous price has no percentage change. |

## Historical data and rollback

No schema migration or automatic ledger rewrite is required. Performance reads recognize the old no-flow signature with nonzero contributions equal to total value in both currencies and zero gross flows. They reconstruct external flows from posted records in memory. Sparse intervals use the ending valuation's display rate. Same-day transfers of matching value cancel across included accounts.

To replace previously stored incorrect valuation amounts, first back up the database and test on a copy. Recalculate affected dates with the existing daily valuation command using the original display currency, then regenerate affected snapshots. Run twice and compare economic values, account coverage and source activity counts. Resolve missing rates before accepting results. Reverting the application leaves the schema compatible. Restore the backup if recalculated rows must also be reverted. No user database was rebuilt during development.

## P1/P2 remediation (post-P0)

| Issue | Behavior and regression coverage |
| --- | --- |
| #290 | Currency is checked at every included point in a performance window, including the carry-in boundary, and mixed windows report partial coverage. See `performance_service_test.rs`. |
| #291 | SMA20 is computed from the full resolved series and then cropped to the visible range so the same date is stable across 1W/1M/3M/1Y/ALL. Tests cover 19/20-day boundaries, gaps and competing sources (`dailySeries.test.ts`). |
| #292 | The Agent panel is keyed by workspace; selecting/running/terminal task state and conversation drafts reset on switch. Tested A → B → A with a running task (`AgentPanel.test.tsx`). |
| #293 | Activity sorts by original timestamp then stable ID before relative formatting; full history paginates in 30-row pages and exposes retry on partial read errors. Tests cover 35 rows, >30-day entries, ties, partial errors and retry. |
| #294 | Dashboard summary, theses and activity are queried independently; each section renders its own loading/error state and retry, and thesis data is shared through one query. |
| #295 | `refresh_all_active_quotes` returns one outcome per eligible asset (`assetId`, `status`, `quote`, `error`), takes an optional `asset_ids` filter to retry failures only. The quotes page reports partial vs total failure and offers failed-only retry; keyboard selection and visible focus remain. |
| #296 | Exported container-query breakpoints keep status bar and quote grids usable with both sidebars at 900 px. Chrome fixture checks at 900 × 600 and 1280 × 800 cover both languages and enlarged text. |
| #297 | Activity titles/relative times and money values use locale-aware `Intl` formatting; tests cover en and zh-CN with USD and EUR values without changing ordering or signs. |
| #298 | Quote cards load two-day summaries in bulk; full history loads only for the selected asset. Refresh invalidation is scoped to refreshed assets and totals. Benchmark below. |
| #299 | `search_workspace` executes workspace-scoped SQL with bounded results, counts and failed-source reporting; frontend debounces edits, cancels stale queries and resets on workspace switch. |
| #300 | Holdings batches asset/quote reads, groups lots once and caches lot-open-date FX conversions by currency and date. Decimal arithmetic preserved. |
| #301 | Progress events no longer invalidate caches; terminal events scope invalidation to the owning workspace/task. Idle status polling backs off to 60 s, active tasks poll every 5 s, terminal tasks stop. |
| #302 | Portfolio, Settings, Options, Quotes and Artifact window routes load lazily behind the feature error boundary; Artifact window remains outside `MainLayout`. |
| #303 | Financial types derive from Zod schemas; query-key factories, refresh helpers and invalidation predicates are shared. A 50% reduction in maintained code was not demonstrated. |
| #304 | Cross-layer regression tests added across the issues above; packaged macOS/Windows cold/warm startup, memory and end-to-end IPC latency remain outstanding. |

## P1/P2 performance and verification

`node scripts/benchmark-quote-reads.mjs` (Node 26, macOS arm64 Apple M1, 50 assets × 1,250 observations, 30 rounds):

| Read strategy | Queries | Rows | JSON bytes | Median ms | p95 ms |
| --- | ---: | ---: | ---: | ---: | ---: |
| Full histories | 50 | 62,500 | 15,937,101 | 103.09 | 220.13 |
| Summaries and selected history | 2 | 1,350 | 342,405 | 1.71 | 3.64 |

Rows read by the quotes view drop by 97.8%; the synthetic SQL read is about 60× faster. This measures SQLite reads and materialization in Node, not IPC, rendering or full-application latency.

Verification for this remediation (Apple M1, Node 26.7.0): `pnpm typecheck`, `pnpm lint`, `pnpm test` (90 files, 660 tests), `cargo fmt --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo test --workspace` (723 tests), `node scripts/check-ipc-registration.mjs` (198 commands) and `node scripts/check-option-ipc-registration.mjs` (17 commands) all passed.

## Work already present outside P0 (historical)

- #290–#297 cover currency windows, SMA20, Agent workspace changes, dashboard history and partial failures, keyboard operation, window layout and localization.
- #298–#303 cover batch quote reads, bounded search, holdings grouping, event invalidation, deferred routes and shared financial schemas. SQLite's built-in lowercase conversion folds ASCII. Literal Chinese matching is covered. Full Unicode case folding remains unverified.
- #304 remains open for desktop platform acceptance. Chrome fixture checks at 900 × 600 and 1280 × 800 cover both languages and enlarged text across four configurations. Packaged macOS and Windows checks, cold and warm startup, memory and end-to-end IPC measurements remain outstanding.

Run `node scripts/benchmark-quote-reads.mjs` with Node 26 for the synthetic SQL comparison. On macOS arm64 with 50 assets and 1,250 observations each, 30 rounds yielded the following results.

| Read strategy | Queries | Rows | Median ms | p95 ms |
| --- | ---: | ---: | ---: | ---: |
| Full histories | 50 | 62,500 | 272.69 | 341.24 |
| Summaries and selected history | 2 | 1,350 | 5.17 | 7.38 |

This measures SQLite reads and materialization in Node. Application-wide speedup and a 50% reduction in maintained code have not been demonstrated.
