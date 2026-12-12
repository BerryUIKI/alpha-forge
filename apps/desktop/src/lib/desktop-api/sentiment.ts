// Sentiment desktop API.
//
// Every response crosses the IPC boundary as `unknown` and is parsed with Zod
// before it reaches a component (AGENTS.md §11). Components must not call
// `invoke` directly.

import { invoke } from "@tauri-apps/api/core";
import { z } from "zod";

export const SentimentLabelSchema = z.enum(["positive", "negative", "neutral"]);
export type SentimentLabel = z.infer<typeof SentimentLabelSchema>;

export const SentimentEngineSchema = z.enum(["llm", "local", "fixture"]);
export type SentimentEngine = z.infer<typeof SentimentEngineSchema>;

export const SentimentLanguageSchema = z.enum(["en", "zh", "unknown"]);
export type SentimentLanguage = z.infer<typeof SentimentLanguageSchema>;

export const SentimentSourceKindSchema = z.enum([
  "fixture",
  "url",
  "text",
  "news_api",
  "sec_edgar",
]);
export type SentimentSourceKind = z.infer<typeof SentimentSourceKindSchema>;

export const SentimentItemSchema = z
  .object({
    id: z.string().min(1),
    workspaceId: z.string().min(1),
    sourceKind: SentimentSourceKindSchema,
    sourceId: z.string().nullable(),
    url: z.string().nullable(),
    title: z.string().min(1),
    snippet: z.string().nullable(),
    content: z.string().nullable(),
    language: SentimentLanguageSchema,
    publishedAt: z.string().nullable(),
    retrievedAt: z.string().min(1),
    dismissedAt: z.string().nullable(),
    createdAt: z.string().min(1),
    updatedAt: z.string().min(1),
  })
  .strict();
export type SentimentItem = z.infer<typeof SentimentItemSchema>;

export const SentimentScoreSchema = z
  .object({
    id: z.string().min(1),
    itemId: z.string().min(1),
    engine: SentimentEngineSchema,
    modelId: z.string().nullable(),
    label: SentimentLabelSchema,
    confidence: z.number().int().min(0).max(100),
    rationale: z.string(),
    scoredAt: z.string().min(1),
  })
  .strict();
export type SentimentScore = z.infer<typeof SentimentScoreSchema>;

export const SentimentListItemSchema = z
  .object({
    item: SentimentItemSchema,
    score: SentimentScoreSchema.nullable(),
  })
  .strict();
export type SentimentListItem = z.infer<typeof SentimentListItemSchema>;

export const SentimentItemDetailSchema = z
  .object({
    item: SentimentItemSchema,
    scores: z.array(SentimentScoreSchema),
    assetIds: z.array(z.string()),
  })
  .strict();
export type SentimentItemDetail = z.infer<typeof SentimentItemDetailSchema>;

export const SentimentSummarySchema = z
  .object({
    total: z.number().int().min(0),
    positive: z.number().int().min(0),
    negative: z.number().int().min(0),
    neutral: z.number().int().min(0),
    unscored: z.number().int().min(0),
    today: z.number().int().min(0),
    dismissed: z.number().int().min(0),
  })
  .strict();
export type SentimentSummary = z.infer<typeof SentimentSummarySchema>;

export const CaptureSentimentReportSchema = z
  .object({
    fetched: z.number().int().min(0),
    stored: z.number().int().min(0),
    duplicates: z.number().int().min(0),
    scored: z.number().int().min(0),
    scoreFailures: z.number().int().min(0),
  })
  .strict();
export type CaptureSentimentReport = z.infer<typeof CaptureSentimentReportSchema>;

/**
 * Counts of undismissed items linked to one instrument. Deliberately carries no
 * score: the thesis page shows "N items point here" and never derives a
 * confidence change from it.
 */
export const SentimentAssetDigestSchema = z
  .object({
    total: z.number().int().min(0),
    positive: z.number().int().min(0),
    negative: z.number().int().min(0),
    neutral: z.number().int().min(0),
    unscored: z.number().int().min(0),
    recent: z.number().int().min(0),
    latestRetrievedAt: z.string().nullable(),
  })
  .strict();
export type SentimentAssetDigest = z.infer<typeof SentimentAssetDigestSchema>;

export interface ListSentimentParams {
  workspaceId: string;
  assetId?: string | null;
  engine?: SentimentEngine | null;
  label?: SentimentLabel | null;
  includeDismissed?: boolean;
  limit?: number;
  offset?: number;
}

export interface CaptureSentimentParams {
  workspaceId: string;
  symbols?: string[];
  scoreNewItems?: boolean;
}

export async function captureSentiment(
  params: CaptureSentimentParams,
): Promise<CaptureSentimentReport> {
  const response: unknown = await invoke("capture_sentiment", {
    workspaceId: params.workspaceId,
    symbols: params.symbols ?? null,
    scoreNewItems: params.scoreNewItems ?? true,
  });
  return CaptureSentimentReportSchema.parse(response);
}

export async function listSentimentItems(
  params: ListSentimentParams,
): Promise<SentimentListItem[]> {
  const response: unknown = await invoke("list_sentiment_items", {
    workspaceId: params.workspaceId,
    filter: {
      assetId: params.assetId ?? null,
      engine: params.engine ?? null,
      label: params.label ?? null,
      includeDismissed: params.includeDismissed ?? false,
      limit: params.limit ?? null,
      offset: params.offset ?? null,
    },
  });
  return z.array(SentimentListItemSchema).parse(response);
}

export async function getSentimentItem(itemId: string): Promise<SentimentItemDetail> {
  const response: unknown = await invoke("get_sentiment_item", { itemId });
  return SentimentItemDetailSchema.parse(response);
}

export async function getSentimentSummary(workspaceId: string): Promise<SentimentSummary> {
  const response: unknown = await invoke("get_sentiment_summary", { workspaceId });
  return SentimentSummarySchema.parse(response);
}

/**
 * Counts for the items linked to one instrument.
 *
 * `recentSince` is an RFC 3339 timestamp; it only affects `recent`. Omitting it
 * yields `recent: 0` rather than an implied default window.
 */
export async function getSentimentAssetDigest(
  workspaceId: string,
  assetId: string,
  recentSince: string | null = null,
): Promise<SentimentAssetDigest> {
  const response: unknown = await invoke("get_sentiment_asset_digest", {
    workspaceId,
    assetId,
    recentSince,
  });
  return SentimentAssetDigestSchema.parse(response);
}

export async function importSentimentUrl(
  workspaceId: string,
  url: string,
  scoreNewItem = true,
): Promise<SentimentItemDetail | null> {
  const response: unknown = await invoke("import_sentiment_url", {
    workspaceId,
    url,
    scoreNewItem,
  });
  return z.nullable(SentimentItemDetailSchema).parse(response);
}

export async function importSentimentText(
  workspaceId: string,
  title: string,
  body: string,
  scoreNewItem = true,
): Promise<SentimentItemDetail | null> {
  const response: unknown = await invoke("import_sentiment_text", {
    workspaceId,
    title,
    body,
    scoreNewItem,
  });
  return z.nullable(SentimentItemDetailSchema).parse(response);
}

export async function rescoreSentimentItem(itemId: string): Promise<SentimentItemDetail> {
  const response: unknown = await invoke("rescore_sentiment_item", { itemId });
  return SentimentItemDetailSchema.parse(response);
}

export async function linkSentimentAsset(itemId: string, assetId: string): Promise<void> {
  await invoke("link_sentiment_asset", { itemId, assetId });
}

export async function unlinkSentimentAsset(itemId: string, assetId: string): Promise<void> {
  await invoke("unlink_sentiment_asset", { itemId, assetId });
}

export async function dismissSentimentItem(itemId: string): Promise<void> {
  await invoke("dismiss_sentiment_item", { itemId });
}

// --- News feed configuration -------------------------------------------------

/** Configured RSS/Atom feed URLs. */
export async function listNewsFeeds(): Promise<string[]> {
  const response: unknown = await invoke("list_news_feeds");
  return z.array(z.string()).parse(response);
}

/** Validates and persists the feed list, returning the normalised result. */
export async function saveNewsFeeds(feeds: string[]): Promise<string[]> {
  const response: unknown = await invoke("save_news_feeds", { feeds });
  return z.array(z.string()).parse(response);
}

/** Provider that will be used for the next capture: "RSS", "FIXTURE", "NONE". */
export async function getNewsProviderStatus(): Promise<string> {
  const response: unknown = await invoke("get_news_provider_status");
  return z.string().parse(response);
}

// --- Local model status ------------------------------------------------------

/**
 * Whether on-device scoring can run.
 *
 * Shown in Settings so a user can tell whether text stays on the machine or is
 * sent to a provider — that distinction is not visible from the page itself.
 */
export const LocalModelStatusSchema = z
  .object({
    workerAvailable: z.boolean(),
    installedLanguages: z.array(z.string()),
    modelsDir: z.string(),
    missingLanguages: z.array(z.string()),
    /**
     * Missing languages this build can fetch itself. A missing language absent
     * from this list has no published ONNX graph, so the UI must not offer an
     * install button for it.
     */
    installableLanguages: z.array(z.string()),
  })
  .strict();
export type LocalModelStatus = z.infer<typeof LocalModelStatusSchema>;

export async function getLocalModelStatus(): Promise<LocalModelStatus> {
  const response: unknown = await invoke("get_local_model_status");
  return LocalModelStatusSchema.parse(response);
}

/** What an install actually did. Files already present are not re-downloaded. */
export const ModelInstallReportSchema = z
  .object({
    language: z.string().min(1),
    alreadyPresent: z.array(z.string()),
    downloaded: z.array(z.string()),
    bytesWritten: z.number().int().min(0),
  })
  .strict();
export type ModelInstallReport = z.infer<typeof ModelInstallReportSchema>;

/**
 * Downloads and verifies the files local scoring needs for one language.
 *
 * Long-running: the English graph is 83 MB. Callers show a pending state for
 * the whole call rather than assuming a progress stream exists.
 */
export async function installLocalModel(language: string): Promise<ModelInstallReport> {
  const response: unknown = await invoke("install_local_model", { language });
  return ModelInstallReportSchema.parse(response);
}
