# M12 review remediation

[Tracker #305](https://github.com/BerryUIKI/alpha-forge/issues/305) · Baseline `fe11153` · Delivery stops after P0. Further verification of lower priorities is paused.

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

## Work already present outside P0

- #290–#297 cover currency windows, SMA20, Agent workspace changes, dashboard history and partial failures, keyboard operation, window layout and localization.
- #298–#303 cover batch quote reads, bounded search, holdings grouping, event invalidation, deferred routes and shared financial schemas. SQLite's built-in lowercase conversion folds ASCII. Literal Chinese matching is covered. Full Unicode case folding remains unverified.
- #304 remains open. Chrome fixture checks at 900 × 600 and 1280 × 800 cover both languages and enlarged text across four configurations. Packaged macOS and Windows checks, cold and warm startup, memory and end-to-end IPC measurements remain outstanding.

Run `node scripts/benchmark-quote-reads.mjs` with Node 26 for the synthetic SQL comparison. On macOS arm64 with 50 assets and 1,250 observations each, 30 rounds yielded the following results.

| Read strategy | Queries | Rows | Median ms | p95 ms |
| --- | ---: | ---: | ---: | ---: |
| Full histories | 50 | 62,500 | 272.69 | 341.24 |
| Summaries and selected history | 2 | 1,350 | 5.17 | 7.38 |

This measures SQLite reads and materialization in Node. Application-wide speedup and a 50% reduction in maintained code have not been demonstrated.
