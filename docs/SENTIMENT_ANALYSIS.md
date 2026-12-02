# Sentiment / Narrative Analysis

**Status:** Phase 1 implemented (capture + LLM scoring + review UI)
**Introduced by:** migration `0025_sentiment_analysis`
**Related:** [`../DATA_MODEL.md`](DATA_MODEL.md), [`../ARCHITECTURE.md`](ARCHITECTURE.md)

## 1. Purpose

AlphaForge already records what the user knows (research documents) and what the
user believes (theses). This module records **what the outside world is saying**
and how it reads over time, so external narrative can be reviewed as evidence
instead of scroll past in a feed.

The feature follows the product loop at the "Information → Knowledge" step:
capture narrative, attach a reasoned judgement, let the user decide whether it
supports or contradicts a thesis.

## 2. Hard product constraint

A sentiment score **never** changes an investment thesis on its own.

- `SentimentService` has no write path to `investment_theses`. Changing a thesis
  confidence remains a deliberate user action through the existing
  `update_thesis_confidence` command.
- Scores are presented with a confidence value and a mandatory one-sentence
  rationale, so an uncertain judgement is never rendered as a bare fact
  (AGENTS.md §3.3).
- The UI shows an explicit disclosure (`sentimentScoreDisclosure`) next to every
  score.

This is the same boundary that governs the Goose proposal flow (AGENTS.md §15).

### 2.1 The thesis cross-link

The link runs in one direction only: the thesis page **reads** a count, and
nothing flows back.

- `get_sentiment_asset_digest(workspaceId, assetId, recentSince)` returns counts
  of undismissed items linked to the thesis's `portfolio_asset_id`
  (`SentimentAssetDigest`). It deliberately carries no score, no label verdict,
  and no suggested delta.
- `ThesisSentimentPrompt` renders those counts plus a link into
  `/sentiment?assetId=…`. It has no control that writes confidence; the
  confidence slider above it remains the only path, and it is the user's.
- A dismissed item is excluded from the digest, so dismissal is final for the
  prompt too rather than only for the sentiment page.
- The digest window (`recentSince`) is supplied by the caller. Omitting it
  returns `recent: 0` rather than an implied default, so the UI can never show
  an "N new" figure it did not actually ask for.

## 3. Architecture

```
NewsProvider (fetch)         ->  raw items
   |
SentimentService (orchestrate) -> normalise -> content hash -> dedupe -> persist
   |
SentimentProvider (score)    ->  label + confidence + rationale
   |
SentimentRepository (SQL)    ->  sentiment_items / sentiment_scores / sentiment_item_assets
   |
commands/sentiment.rs        ->  thin DTO boundary
   |
lib/desktop-api/sentiment.ts ->  Zod validation
   |
pages/sentiment/             ->  summary cards + list + detail
```

Capture and scoring are deliberately separate steps. Capture must work with no
API key and no network; a scoring failure leaves the item persisted and visible
as `unscored`, retryable from the UI.

### 3.1 NewsProvider

`apps/desktop/src-tauri/src/providers/news/mod.rs`

```rust
pub trait NewsProvider: Send + Sync {
    fn id(&self) -> &'static str;
    fn priority(&self) -> u32;
    fn capabilities(&self) -> NewsProviderCapabilities;
    fn rate_limit(&self) -> NewsRateLimit;
    async fn fetch_items(&self, query: &NewsQuery) -> Result<Vec<RawNewsItem>, AppError>;
}
```

Two providers ship in Phase 1:

| Provider | Purpose | Requires network |
| --- | --- | --- |
| `FixtureNewsProvider` | Deterministic six-item bilingual corpus (three English, three Chinese). Keeps the pipeline testable and demoable offline, and is the fallback on a fresh install. | No |
| `RssNewsProvider` | Real RSS 2.0 / Atom capture from user-configured feed URLs. | Yes |

`RssNewsProvider` is built per capture from the `sentiment.news_feeds` setting,
so changing feeds takes effect without restarting the app. When at least one
feed is configured it takes precedence over the fixture corpus; an empty list
falls back to the fixture.

Feed URLs are user settings, not agent output. They are validated at write time
with the same policy as every other outbound request (HTTPS only, public
hostname, no credentials, no custom port), capped at 20 feeds, and duplicates
are rejected. The settings UI reports the active source (`RSS`, `FIXTURE`, or
`NONE`) so a user can tell real data from demo data.

Parsing uses `quick-xml`, which is already in the dependency tree via
`tauri-utils -> plist`; declaring it directly adds no new crate. Fetching goes
through `documents::web_import::fetch_text_resource`, the same hardened path as
web-page import, so there is exactly one implementation of the SSRF policy.

### 3.2 SentimentProvider

`apps/desktop/src-tauri/src/providers/sentiment/mod.rs`

```rust
pub trait SentimentProvider: Send + Sync {
    fn engine(&self) -> SentimentEngine;
    fn model_id(&self) -> Option<String>;
    async fn score(&self, input: &ScoreInput) -> Result<ScoreOutput, AppError>;
}
```

Phase 1 registers `LlmSentimentProvider`, which calls the OpenAI Responses API
with a strict JSON schema (`label`, `confidence`, `rationale`). It reuses the
canonical credential lookup, so users configure one key (`openai.api_key`) for
both research and scoring. Chinese input asks for a Chinese rationale.

The prompt classifies the **expected effect on fundamentals**, not the tone of
the writing, and instructs the model to answer `neutral` when the text is
factual, mixed, or too thin.

### 3.3 Local models (Phase 2, not yet implemented)

Phase 2 adds a `LocalSentimentProvider` that runs offline. Per
[ADR-0010](../DECISIONS/0010-managed-agent-worker-subprocess.md), native
inference belongs in the `alphaforge-agent-worker` subprocess rather than linked
into Tauri, so a model crash cannot take down the application.

Model selection is constrained by licensing. This repository is AGPL-3.0 and
permits commercial use, so **CC BY-NC-SA weights are not acceptable**.

| Language | Candidate | License | Notes |
| --- | --- | --- | --- |
| English | `mrm8488/distilroberta-finetuned-financial-news-sentiment-analysis` | Apache-2.0 | Three-way labels, Financial PhraseBank-derived |
| Chinese | `bardsai/finance-sentiment-zh-base` | Apache-2.0 | Three-way labels |
| English | `ProsusAI/finbert` | **CC BY-NC-SA 4.0 — rejected** | Non-commercial; conflicts with this repository's licensing |
| Mixed | FinGPT v3 (LoRA) | MIT | Requires GPU; heavier integration |

Both accepted models emit the same three-label space as the LLM schema, so the
`SentimentLabel` enum is shared and the UI needs no branching.

Open questions for Phase 2 (must be resolved before shipping):

- package size impact of an ONNX/Transformer runtime on the NSIS installer;
- first-run model download versus bundling;
- which crate (`ort` or `candle`) is justified under AGENTS.md §1.2.

## 4. Data model

Three tables, defined in `apps/desktop/src-tauri/migrations/0025_sentiment_analysis.sql`.

### `sentiment_items`

| Column | Notes |
| --- | --- |
| `id` | UUID |
| `workspace_id` | FK → `workspaces(id)` |
| `source_kind` | `fixture` / `url` / `text` / `news_api` / `sec_edgar` |
| `source_id` | Provider-native identifier when one exists |
| `url`, `title`, `snippet`, `content` | Content is truncated to 20 000 characters |
| `language` | `en` / `zh` / `unknown` |
| `content_hash` | `UNIQUE(workspace_id, content_hash)` — the de-duplication key |
| `published_at`, `retrieved_at` | Provenance timestamps |
| `dismissed_at` | Soft dismissal; dismissed items leave the default list and summary |

`content_hash` is SHA-256 over **workspace + normalised title + URL**, and
deliberately excludes the body. Two captures of the same headline from the same
source are the same narrative even if the article text was edited; hashing the
body would re-insert an item on every refresh.

### `sentiment_scores`

One row per `(item_id, engine)`, enforced by `UNIQUE(item_id, engine)`. Storing
scores separately means the same item can carry both an LLM verdict and a local
model verdict, and re-scoring replaces the previous verdict from the same engine
rather than accumulating contradictory rows.

The UI prefers `llm`, then `local`, then `fixture`.

### `sentiment_item_assets`

`(item_id, asset_id)` join to `assets`. Linking is always a user action.

## 5. URL import safety

`import_sentiment_url` reuses `documents::web_import::fetch_web_page`, which
already enforces:

- HTTPS only, no credentials in the URL, no custom ports;
- public hostnames only (private, loopback, link-local and multicast ranges
  rejected after DNS resolution, defeating DNS-rebinding to local services);
- 5 MB response cap and at most 3 redirects;
- HTML or plain text content types only.

No new network code was added for this feature. The WebView never fetches the
URL.

## 6. Commands

| Command | Purpose |
| --- | --- |
| `capture_sentiment` | Fetch from the preferred `NewsProvider` and store new items |
| `list_sentiment_items` | Filter by asset, engine, label, dismissal; paginated |
| `get_sentiment_item` | One item with every score and linked assets |
| `get_sentiment_summary` | Counts backing the summary cards |
| `import_sentiment_url` | Import one web page |
| `import_sentiment_text` | Import pasted text |
| `rescore_sentiment_item` | Re-run the active engine on one item |
| `link_sentiment_asset` / `unlink_sentiment_asset` | Manual instrument association |
| `dismiss_sentiment_item` | Soft dismissal |
| `list_news_feeds` / `save_news_feeds` | Read and persist RSS/Atom feed URLs |
| `get_news_provider_status` | Which provider the next capture will use |

All are registered in `lib.rs` and mirrored in `lib/desktop-api/sentiment.ts`
with Zod schemas. `scripts/check-ipc-registration.mjs` enforces parity.

## 7. Testing

- `providers::news` and `providers::sentiment` — unit tests for query
  validation, label parsing, prompt construction, truncation, and credential
  failure.
- `database::repositories::sentiment_repository_test` — de-duplication, upsert
  semantics, filtering, dismissal, summary counts.
- `services::sentiment_service_test` — capture accounting, idempotency across
  runs, and the rule that a scoring failure keeps the item.
- `pages/sentiment/SentimentPage.test.tsx` — empty, success, error, capture, and
  "unscored is shown as unscored" states.
- `providers::news::rss` — RSS and Atom parsing, entity and CDATA handling,
  markup stripping, date formats, invalid-feed rejection, feed caps.
- `services::news_feed_service` — URL validation, de-duplication, cap.
- `services::sentiment_service_test` — configured feeds take precedence over
  the fixture; an empty list falls back; an invalid stored feed surfaces a
  validation error.
- `pages/settings/NewsFeedSettings.test.tsx` — add, remove, save failure, load
  failure.
- `features/thesis/components/ThesisSentimentPrompt.test.tsx` — empty state,
  counts and disclosure, deep-link href, load failure, and the negative
  assertion that the prompt reads exactly one function and never writes a
  confidence.

Run them with:

```bash
cargo test -p alpha-forge sentiment
pnpm vitest run apps/desktop/src/pages/sentiment
pnpm vitest run apps/desktop/src/features/thesis
```

## 8. Known gaps

- Feed discovery is not implemented: the user must supply a feed URL rather than
  a site URL.
- Only RSS 2.0 and Atom are parsed. JSON Feed is not supported.
- Symbol matching is substring-based over entry text, so a ticker that also
  appears as an ordinary word can produce false positives. The user reviews
  before linking, so this is a capture-quality limit, not a correctness one.
- Scoring is one HTTP call per item; batching is not implemented.
- Local models are not implemented (Phase 2).
- There is no cross-ticker aggregation or trend chart yet.
- The thesis prompt is a one-way read. There is no "attach this item as
  evidence" action; a user who wants the item on the thesis record adds it
  manually through the existing evidence form.
- `watchlists` (`0001_initial.sql`) exists but is unreferenced; automatic
  per-watchlist capture is not wired.
