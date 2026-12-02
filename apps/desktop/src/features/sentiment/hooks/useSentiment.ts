// Sentiment feature hooks.
//
// Server state lives in React Query (AGENTS.md §9.4); no local duplication of
// list or summary data. Query keys mirror the `AGENT_KEYS` shape used by the
// agent feature so invalidation stays predictable.

import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { desktopApi } from "@/lib/desktop-api";
import type {
  CaptureSentimentParams,
  ListSentimentParams,
  SentimentEngine,
  SentimentLabel,
} from "@/lib/desktop-api/sentiment";

export const SENTIMENT_KEYS = {
  all: ["sentiment"] as const,
  lists: (workspaceId: string) =>
    [...SENTIMENT_KEYS.all, "list", workspaceId] as const,
  list: (
    workspaceId: string,
    filter: { assetId?: string | null; label?: SentimentLabel | null; engine?: SentimentEngine | null },
  ) =>
    [
      ...SENTIMENT_KEYS.lists(workspaceId),
      filter.assetId ?? null,
      filter.label ?? null,
      filter.engine ?? null,
    ] as const,
  summary: (workspaceId: string) =>
    [...SENTIMENT_KEYS.all, "summary", workspaceId] as const,
  assetDigest: (workspaceId: string, assetId: string) =>
    [...SENTIMENT_KEYS.all, "asset-digest", workspaceId, assetId] as const,
  item: (itemId: string) => [...SENTIMENT_KEYS.all, "item", itemId] as const,
};

export interface SentimentListFilter {
  assetId?: string | null;
  label?: SentimentLabel | null;
  engine?: SentimentEngine | null;
  includeDismissed?: boolean;
  limit?: number;
}

function toListParams(workspaceId: string, filter: SentimentListFilter): ListSentimentParams {
  return {
    workspaceId,
    assetId: filter.assetId ?? null,
    label: filter.label ?? null,
    engine: filter.engine ?? null,
    includeDismissed: filter.includeDismissed ?? false,
    limit: filter.limit,
  };
}

export function useSentimentItems(workspaceId: string, filter: SentimentListFilter = {}) {
  return useQuery({
    queryKey: SENTIMENT_KEYS.list(workspaceId, filter),
    queryFn: () => desktopApi.sentiment.listSentimentItems(toListParams(workspaceId, filter)),
    enabled: Boolean(workspaceId),
  });
}

export function useSentimentSummary(workspaceId: string) {
  return useQuery({
    queryKey: SENTIMENT_KEYS.summary(workspaceId),
    queryFn: () => desktopApi.sentiment.getSentimentSummary(workspaceId),
    enabled: Boolean(workspaceId),
  });
}

/**
 * Counts of items linked to one instrument, for the thesis page.
 *
 * The window is a parameter so the caller — not this hook — decides how "recent"
 * is defined; passing `null` returns `recent: 0` instead of an implied default.
 */
export function useSentimentAssetDigest(
  workspaceId: string,
  assetId: string | null | undefined,
  recentSince: string | null = null,
) {
  return useQuery({
    queryKey: SENTIMENT_KEYS.assetDigest(workspaceId, assetId ?? ""),
    queryFn: () =>
      desktopApi.sentiment.getSentimentAssetDigest(workspaceId, assetId as string, recentSince),
    enabled: Boolean(workspaceId) && Boolean(assetId),
  });
}

export function useSentimentItem(itemId: string | null) {
  return useQuery({
    queryKey: SENTIMENT_KEYS.item(itemId ?? ""),
    queryFn: () => desktopApi.sentiment.getSentimentItem(itemId as string),
    enabled: Boolean(itemId),
  });
}

/** Invalidates everything a write can affect: lists, summary, and one detail. */
function useInvalidateSentiment(workspaceId: string) {
  const queryClient = useQueryClient();
  return (itemId?: string) => {
    void queryClient.invalidateQueries({ queryKey: SENTIMENT_KEYS.lists(workspaceId) });
    void queryClient.invalidateQueries({ queryKey: SENTIMENT_KEYS.summary(workspaceId) });
    // The thesis page's digest is derived from the same rows, so it must not
    // keep showing pre-write counts.
    void queryClient.invalidateQueries({
      queryKey: [...SENTIMENT_KEYS.all, "asset-digest", workspaceId],
    });
    if (itemId) {
      void queryClient.invalidateQueries({ queryKey: SENTIMENT_KEYS.item(itemId) });
    }
  };
}

export function useCaptureSentiment(workspaceId: string) {
  const invalidate = useInvalidateSentiment(workspaceId);
  return useMutation({
    mutationFn: (params: Omit<CaptureSentimentParams, "workspaceId">) =>
      desktopApi.sentiment.captureSentiment({ workspaceId, ...params }),
    onSuccess: () => invalidate(),
  });
}

export function useImportSentimentUrl(workspaceId: string) {
  const invalidate = useInvalidateSentiment(workspaceId);
  return useMutation({
    mutationFn: (url: string) => desktopApi.sentiment.importSentimentUrl(workspaceId, url),
    onSuccess: () => invalidate(),
  });
}

export function useImportSentimentText(workspaceId: string) {
  const invalidate = useInvalidateSentiment(workspaceId);
  return useMutation({
    mutationFn: (input: { title: string; body: string }) =>
      desktopApi.sentiment.importSentimentText(workspaceId, input.title, input.body),
    onSuccess: () => invalidate(),
  });
}

export function useRescoreSentimentItem(workspaceId: string) {
  const invalidate = useInvalidateSentiment(workspaceId);
  return useMutation({
    mutationFn: (itemId: string) => desktopApi.sentiment.rescoreSentimentItem(itemId),
    onSuccess: (detail) => invalidate(detail.item.id),
  });
}

export function useDismissSentimentItem(workspaceId: string) {
  const invalidate = useInvalidateSentiment(workspaceId);
  return useMutation({
    mutationFn: (itemId: string) => desktopApi.sentiment.dismissSentimentItem(itemId),
    onSuccess: () => invalidate(),
  });
}

export function useLinkSentimentAsset(workspaceId: string) {
  const invalidate = useInvalidateSentiment(workspaceId);
  return useMutation({
    mutationFn: (input: { itemId: string; assetId: string }) =>
      desktopApi.sentiment.linkSentimentAsset(input.itemId, input.assetId),
    onSuccess: (_, variables) => invalidate(variables.itemId),
  });
}

export function useUnlinkSentimentAsset(workspaceId: string) {
  const invalidate = useInvalidateSentiment(workspaceId);
  return useMutation({
    mutationFn: (input: { itemId: string; assetId: string }) =>
      desktopApi.sentiment.unlinkSentimentAsset(input.itemId, input.assetId),
    onSuccess: (_, variables) => invalidate(variables.itemId),
  });
}
