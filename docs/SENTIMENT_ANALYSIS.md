# Sentiment / Narrative Analysis

**Status:** Operational. Capture (RSS/Atom and fixture), LLM and on-device scoring, review UI, thesis cross-link, and per-item instrument links are implemented.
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

Two providers ship:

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

`LlmSentimentProvider` calls the OpenAI Responses API
with a strict JSON schema (`label`, `confidence`, `rationale`). It reuses the
canonical credential lookup, so users configure one key (`openai.api_key`) for
both research and scoring. Chinese input asks for a Chinese rationale.

The prompt classifies the **expected effect on fundamentals**, not the tone of
the writing, and instructs the model to answer `neutral` when the text is
factual, mixed, or too thin.

### 3.3 Local models (implemented)

Local scoring runs in the `alphaforge-agent-worker` subprocess, per
[ADR-0010](DECISIONS/0010-managed-agent-worker-subprocess.md): ONNX Runtime is
linked into the worker, not into Tauri, so a model or runtime crash kills a
subprocess rather than the application.

**Runtime: `ort` 2.0 (MIT OR Apache-2.0).** Chosen over `candle` because
`candle-transformers` has no sequence-classification head — using it would mean
implementing pooling and a classification layer by hand and verifying weight
loading against each checkpoint. `ort` links ONNX Runtime statically, so the
bundle ships no extra `.dll`; the cost is a one-off ~360 MB download into the
`ort` build cache at compile time (verified: the built binary runs standalone).

**Model selection is constrained by licensing.** This repository is AGPL-3.0 and
permits commercial use, so **CC BY-NC-SA weights are not acceptable**.

| Language | Checkpoint | License | Native label order |
| --- | --- | --- | --- |
| English | `Xenova/distilroberta-finetuned-financial-news-sentiment-analysis` (int8 ONNX, 83 MB) | Apache-2.0 | `[negative, neutral, positive]` |
| Chinese | `bardsai/finance-sentiment-zh-base` | Apache-2.0 | `[positive, neutral, negative]` |
| English | `ProsusAI/finbert` | **CC BY-NC-SA 4.0 — rejected** | — |

The differing label order is the single most dangerous detail in this subsystem
and is why `crates/sentiment-models/src/lib.rs` declares it per model:
the engine remaps to a canonical `[positive, negative, neutral]` before anything
is stored. A test asserts the two models' orders differ, so a future edit cannot
quietly assume a shared order.

**Delivery: downloaded on first use, never bundled.** An 83 MB+ artefact for a
feature many users never enable is a poor trade for every installer. The
download is pinned by SHA-256; a mismatch deletes the partial file instead of
handing a corrupt graph to ONNX Runtime. URLs are validated by the same policy
as every other outbound request (HTTPS only, public host), and the body is
capped at 512 MB while streaming.

**Installing from the app.** `install_local_model(language)` in
`commands/sentiment.rs` is the in-app trigger; `services/local_model_service.rs`
decides what a language needs. Settings offers a download button for each
language `get_local_model_status` reports as missing *and* installable, so the
Chinese checkpoint (below) never gets a button that would fail.

- The manifest lives in `crates/sentiment-models`, a data-only crate. Both the
  host and the worker read it, so neither can install a file the other will not
  load. It cannot stay in `agent-worker`: that crate is a binary linking ONNX
  Runtime, and a host dependency on it would pull ONNX Runtime into Tauri,
  which ADR-0010 forbids.
- A complete, digest-verified install is idempotent and performs no request, so
  a second press of the button does not re-fetch 83 MB.
- The tokenizer is fetched and verified against the **raw published digest** —
  the same `curl -L <url> | sha256sum` that reproduces the ONNX pin — and then
  converted locally to the tokenizers 2.0 form the worker's reader accepts,
  with `padding` cleared. Converting at install time means a bad download fails
  while the user is looking at the button, not on the first item they score.
- A language with no published ONNX graph returns a validation error naming the
  export command rather than issuing a request that would 404.

**Chinese model: exported locally, not downloaded.**
`bardsai/finance-sentiment-zh-base` publishes PyTorch weights only — no ONNX
graph exists in the repository. The manifest therefore records it as
`ModelSource::ExportedLocally` rather than a download that would 404, and
`scripts/export-sentiment-onnx.py` produces the file:

```bash
python scripts/export-sentiment-onnx.py     bardsai/finance-sentiment-zh-base zh.full.onnx
# then int8-quantise (see below) and place as <models-dir>/zh.onnx
```

Two things about the export are not incidental:

- **The graph binds two inputs**, `input_ids` and `attention_mask`. BERT accepts
  an optional `token_type_ids`; the worker passes two tensors, so the export
  supplies zeros internally. Measured effect: identical logits
  (`max abs diff: 0.0`) with and without it.
- **The export verifies itself** against the PyTorch source on five samples,
  comparing both logits (tolerance 1e-4) and argmax, and exits non-zero on
  disagreement. A graph that exports cleanly but scores differently is worse
  than no graph.

The tokenizer also needs two fixes before the worker can read it: it must be
converted to tokenizers 2.0 format with `tk_convert::canonicalize_file`, and its
`padding: Fixed 512` must be cleared — otherwise every request is padded to 512
tokens regardless of length.

**Quantisation.** The raw export is 409 MB; dynamic int8 quantisation brings it
to 103 MB. On 14 Chinese samples spanning clear and ambiguous finance text, the
quantised model's argmax disagreed with the full-precision model on **zero**
cases (max logit deviation 1.35, which does not cross any decision boundary).
The worker pins the quantised file's SHA-256, so a different export is refused
rather than scored with.

The English model's tokenizer is a byte-level BPE with no normalizer; the
Chinese one is WordPiece with a `BertNormalizer`. That difference is why
`tokenizers` is built with `normalizers`, `wordpiece` and `unicode-scripts`
enabled — omitting them fails at load time only for Chinese.

**Confidence reporting.** A three-class headline classifier routinely returns
p≈1.0 for an unambiguous sentence. That is a ranking signal, not calibration, and
the input it saw is a headline rather than an article. The stored confidence is
capped at 90 and the rationale reports the raw probability, so the number never
reads as more certainty than exists.

**Routing.** `FallbackSentimentProvider` prefers local when a model exists for
the item's language, and falls through to the LLM engine when the local engine
fails. A broken local engine must not make the feature unusable when a key is
configured.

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

`(item_id, asset_id)` join to `assets`. Linking is always a user action, and the
only surface that creates or removes one is the sentiment detail panel's
`SentimentAssetLinks` component. It is multi-valued — one item can concern
several instruments — and capture never writes this table, so an item is linked
only because the user said so. The thesis surface's `get_sentiment_asset_digest`
counts rows here, which is why an item that is never linked is invisible to the
thesis prompt.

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
| `get_local_model_status` | Worker availability, installed and missing model languages |
| `install_local_model` | Download and verify a local model for one language |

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
- `pages/sentiment/components/SentimentAssetLinks.test.tsx` — linked instruments
  render by code rather than raw id, an archived link stays removable, link and
  unlink both go through their mutation, a failure surfaces as an alert, and the
  component never reaches into thesis data.
- `providers::news::rss` — RSS and Atom parsing, entity and CDATA handling,
  markup stripping, date formats, invalid-feed rejection, feed caps.
- `services::news_feed_service` — URL validation, de-duplication, cap.
- `services::sentiment_service_test` — configured feeds take precedence over
  the fixture; an empty list falls back; an invalid stored feed surfaces a
  validation error.
- `pages/settings/NewsFeedSettings.test.tsx` — add, remove, save failure, load
  failure.
- `agent-worker::local_sentiment` — label remapping for both checkpoints'
  differing orders, duplicate/unknown label rejection, softmax normalisation,
  non-distribution rejection, missing-model reporting.
- `sentiment-models` — the two checkpoints declare different label orders,
  every model declares a full distinct three-way set, and only English is
  downloadable.
- `providers::sentiment::local` — probability-to-score conversion, confidence
  cap, unknown-language routing, availability checks, error codes.
- `services::model_download_service` — digest pinning is mandatory, insecure
  targets are rejected before any bytes move, a known digest verifies.
- `services::local_model_service` — an unknown language names the supported
  ones, the Chinese checkpoint is refused with the export command instead of
  being downloaded, a missing digest stops before any request, a verified
  install fetches nothing, a wrong or zero-byte file is not treated as
  installed, and a non-tokenizer download is never published.
- `sentiment_models` — both checkpoints pin full digests, declare distinct
  three-way label sets, and only English is downloadable.
- `pages/settings/LocalModelSettings.test.tsx` — pending, success, failure and
  already-installed states, plus the negative assertion that no button is
  offered for a language the backend does not report as installable.
- `tests/local_sentiment_e2e.rs` — drives the real worker binary against a real
  ONNX model. `#[ignore]`d by default; needs `SENTIMENT_MODELS_DIR`.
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

The real-inference test, which is skipped unless you point it at downloaded
models:

```bash
SENTIMENT_MODELS_DIR=/path/to/models cargo test -p alpha-forge   --test local_sentiment_e2e -- --ignored --nocapture
```

Model files live in `<app data dir>/sentiment-models/` as `<language>.onnx` and
`<language>.tokenizer.json`. The tokenizer must be in tokenizers 2.0 format;
convert a Hugging Face 1.0 `tokenizer.json` with `tk_convert::canonicalize_file`.

## 8. Known gaps

- Feed discovery is not implemented: the user must supply a feed URL rather than
  a site URL.
- Only RSS 2.0 and Atom are parsed. JSON Feed is not supported.
- Symbol matching is substring-based over entry text, so a ticker that also
  appears as an ordinary word can produce false positives. The user reviews
  before linking, so this is a capture-quality limit, not a correctness one.
- Scoring is one HTTP call per item; batching is not implemented.
- The Chinese ONNX graph is produced by a local export step, not downloaded; without running that step, Chinese text reports `model_not_installed` and scores via the LLM engine.
- Only the English model can be installed from the app. The Chinese checkpoint still needs the local export step (previous bullet); the settings panel offers no download button for it and the command returns an error naming the export script.
- Installation is a single request with no progress stream: the panel shows an indeterminate pending state for the duration of an 83 MB download.
- `get_local_model_status` reports installed languages by file presence, not by digest — hashing an 83 MB graph on every settings render would cost more than the answer is worth. `install_local_model` verifies the digest before deciding a file is usable, so a corrupt file is re-fetched there.
- There is no cross-ticker aggregation or trend chart yet.
- The thesis prompt is a one-way read. There is no "attach this item as
  evidence" action; a user who wants the item on the thesis record adds it
  manually through the existing evidence form.
- `watchlists` (`0001_initial.sql`) exists but is unreferenced; automatic
  per-watchlist capture is not wired.
