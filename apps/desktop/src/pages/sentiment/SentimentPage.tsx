/**
 * SentimentPage — narrative and sentiment review surface.
 *
 * Layout: summary cards -> filterable list -> detail panel.
 *
 * Deliberate product constraint: nothing on this page changes an investment
 * thesis. Scores are shown as analysis with an explicit disclosure, and linking
 * an item to an instrument is a user action.
 */

import { useMemo, useState } from "react";
import {
  Activity,
  Plus,
  RefreshCw,
  WifiOff,
} from "lucide-react";
import { ConfirmDialog } from "@/components/common/ConfirmDialog";
import { EmptyState } from "@/components/common/EmptyState";
import { ErrorState } from "@/components/common/ErrorState";
import { LoadingSpinner } from "@/components/common/LoadingSpinner";
import { PageContainer } from "@/components/layout/PageContainer";
import { useActiveWorkspaceId } from "@/features/workspace/hooks/useActiveWorkspace.context";
import { useNetworkStatus } from "@/hooks/useNetworkStatus";
import { useLocale } from "@/lib/i18n/useLocale";
import { formatMessage } from "@/lib/i18n/locale";
import { cn } from "@/lib/utils";
import type { SentimentLabel } from "@/lib/desktop-api/sentiment";
import { SentimentDetailPanel } from "./components/SentimentDetailPanel";
import { SentimentListItemRow } from "./components/SentimentListItemRow";
import { SentimentSummaryCards } from "./components/SentimentSummaryCards";
import {
  useCaptureSentiment,
  useDismissSentimentItem,
  useImportSentimentText,
  useImportSentimentUrl,
  useSentimentItems,
  useSentimentSummary,
} from "@/features/sentiment/hooks/useSentiment";

type LabelFilter = SentimentLabel | "all";

/** Explicit key map — `t()` is typed, so dynamic key construction is not allowed. */
const LABEL_TEXT: Record<LabelFilter, (t: (key: never) => string) => string> = {
  all: (t) => t("sentimentFilterAll" as never),
  positive: (t) => t("sentimentPositive" as never),
  negative: (t) => t("sentimentNegative" as never),
  neutral: (t) => t("sentimentNeutral" as never),
};

export function SentimentPage() {
  const { t } = useLocale();
  const workspaceId = useActiveWorkspaceId();
  const { isOnline } = useNetworkStatus();

  const [labelFilter, setLabelFilter] = useState<LabelFilter>("all");
  const [selectedId, setSelectedId] = useState<string | null>(null);
  const [pendingDismiss, setPendingDismiss] = useState<string | null>(null);
  const [importOpen, setImportOpen] = useState(false);
  const [importUrl, setImportUrl] = useState("");
  const [importTitle, setImportTitle] = useState("");
  const [importBody, setImportBody] = useState("");
  const [importMode, setImportMode] = useState<"url" | "text">("url");
  const [notice, setNotice] = useState<string | null>(null);

  const filter = useMemo(
    () => ({ label: labelFilter === "all" ? null : labelFilter }),
    [labelFilter],
  );

  const itemsQuery = useSentimentItems(workspaceId, filter);
  const summaryQuery = useSentimentSummary(workspaceId);
  const captureMutation = useCaptureSentiment(workspaceId);
  const importUrlMutation = useImportSentimentUrl(workspaceId);
  const importTextMutation = useImportSentimentText(workspaceId);
  const dismissMutation = useDismissSentimentItem(workspaceId);

  const items = itemsQuery.data ?? [];
  const selected = items.find((row) => row.item.id === selectedId) ?? null;

  const handleCapture = () => {
    setNotice(null);
    captureMutation.mutate(
      { symbols: [], scoreNewItems: true },
      {
        onSuccess: (report) => {
          setNotice(
            formatMessage(t("sentimentCaptureDone"), {
              stored: String(report.stored),
              duplicates: String(report.duplicates),
              scored: String(report.scored),
            }) +
              (report.scoreFailures > 0
                ? ` · ${formatMessage(t("sentimentScoreFailed"), {
                    count: String(report.scoreFailures),
                  })}`
                : ""),
          );
        },
      },
    );
  };

  const handleImport = () => {
    setNotice(null);
    if (importMode === "url") {
      importUrlMutation.mutate(importUrl.trim(), {
        onSuccess: (detail) => {
          setImportUrl("");
          setImportOpen(false);
          if (detail) setSelectedId(detail.item.id);
          else setNotice(t("sentimentCaptureDone"));
        },
      });
      return;
    }
    importTextMutation.mutate(
      { title: importTitle.trim(), body: importBody },
      {
        onSuccess: (detail) => {
          setImportTitle("");
          setImportBody("");
          setImportOpen(false);
          if (detail) setSelectedId(detail.item.id);
        },
      },
    );
  };

  if (!workspaceId) {
    return (
      <PageContainer>
        <EmptyState title={t("sentimentNoItems")} description={t("sentimentNoItemsHint")} />
      </PageContainer>
    );
  }

  const summary = summaryQuery.data;
  const isLoading = itemsQuery.isLoading || summaryQuery.isLoading;
  const loadError = itemsQuery.error ?? summaryQuery.error;
  const isBusy =
    captureMutation.isPending || importUrlMutation.isPending || importTextMutation.isPending;

  return (
    <PageContainer className="min-h-0">
      <header className="flex flex-wrap items-start justify-between gap-4">
        <div>
          <h1 className="text-2xl font-semibold tracking-tight">{t("sentimentTitle")}</h1>
          <p className="mt-1 text-sm text-muted-foreground">{t("sentimentSubtitle")}</p>
        </div>
        <div className="flex items-center gap-2">
          <button
            type="button"
            onClick={() => setImportOpen((open) => !open)}
            className="inline-flex items-center gap-2 rounded-md border border-input bg-background px-3 py-2 text-sm font-medium hover:bg-accent"
          >
            <Plus className="h-4 w-4" aria-hidden="true" />
            {importMode === "url" ? t("sentimentImportUrl") : t("sentimentImportText")}
          </button>
          <button
            type="button"
            onClick={handleCapture}
            disabled={isBusy || !isOnline}
            className="inline-flex items-center gap-2 rounded-md bg-primary px-3 py-2 text-sm font-medium text-primary-foreground hover:bg-primary/90 disabled:opacity-50"
          >
            <RefreshCw
              className={cn("h-4 w-4", captureMutation.isPending && "animate-spin")}
              aria-hidden="true"
            />
            {t("sentimentCapture")}
          </button>
        </div>
      </header>

      {!isOnline && (
        <div
          role="status"
          className="flex items-center gap-2 rounded-md border border-amber-500/40 bg-amber-500/10 px-3 py-2 text-sm"
        >
          <WifiOff className="h-4 w-4" aria-hidden="true" />
          {t("sentimentOffline")}
        </div>
      )}

      {notice && (
        <div role="status" className="rounded-md border bg-muted px-3 py-2 text-sm">
          {notice}
        </div>
      )}

      {importOpen && (
        <section
          aria-label={t("sentimentImportUrl")}
          className="rounded-lg border bg-card p-4 shadow-sm"
        >
          <div className="mb-3 flex gap-2" role="tablist">
            {(["url", "text"] as const).map((mode) => (
              <button
                key={mode}
                type="button"
                role="tab"
                aria-selected={importMode === mode}
                onClick={() => setImportMode(mode)}
                className={cn(
                  "rounded-md px-3 py-1.5 text-sm",
                  importMode === mode
                    ? "bg-primary text-primary-foreground"
                    : "border border-input hover:bg-accent",
                )}
              >
                {mode === "url" ? t("sentimentImportUrl") : t("sentimentImportText")}
              </button>
            ))}
          </div>

          {importMode === "url" ? (
            <div className="flex flex-wrap items-center gap-2">
              <input
                type="url"
                value={importUrl}
                onChange={(event) => setImportUrl(event.target.value)}
                placeholder="https://"
                aria-label={t("sentimentImportUrl")}
                className="min-w-0 flex-1 rounded-md border border-input bg-background px-3 py-2 text-sm"
              />
              <button
                type="button"
                onClick={handleImport}
                disabled={!importUrl.trim() || importUrlMutation.isPending}
                className="rounded-md bg-primary px-3 py-2 text-sm font-medium text-primary-foreground disabled:opacity-50"
              >
                {t("sentimentImportUrl")}
              </button>
            </div>
          ) : (
            <div className="space-y-2">
              <input
                value={importTitle}
                onChange={(event) => setImportTitle(event.target.value)}
                placeholder={t("sentimentTitle")}
                aria-label="title"
                className="w-full rounded-md border border-input bg-background px-3 py-2 text-sm"
              />
              <textarea
                value={importBody}
                onChange={(event) => setImportBody(event.target.value)}
                rows={4}
                aria-label="body"
                className="w-full rounded-md border border-input bg-background px-3 py-2 text-sm"
              />
              <button
                type="button"
                onClick={handleImport}
                disabled={!importTitle.trim() || importTextMutation.isPending}
                className="rounded-md bg-primary px-3 py-2 text-sm font-medium text-primary-foreground disabled:opacity-50"
              >
                {t("sentimentImportText")}
              </button>
            </div>
          )}

          {(importUrlMutation.error || importTextMutation.error) && (
            <p role="alert" className="mt-2 text-sm text-destructive">
              {t("sentimentCaptureFailed")}
            </p>
          )}
        </section>
      )}

      {isLoading && <LoadingSpinner />}

      {!isLoading && loadError && (
        <ErrorState
          title={t("sentimentLoadFailed")}
          message={t("sentimentLoadFailed")}
          retryLabel={t("sentimentCapture")}
          onRetry={() => {
            void itemsQuery.refetch();
            void summaryQuery.refetch();
          }}
        />
      )}

      {!isLoading && !loadError && summary && (
        <>
          <SentimentSummaryCards summary={summary} />

          <div className="grid min-h-0 flex-1 grid-cols-1 gap-4 lg:grid-cols-[minmax(280px,380px)_1fr]">
            <section aria-label={t("sentimentTitle")} className="min-h-0 space-y-3">
              <div className="flex items-center gap-2" role="group" aria-label={t("sentimentFilterLabel")}>
                {(["all", "positive", "negative", "neutral"] as LabelFilter[]).map((value) => (
                  <button
                    key={value}
                    type="button"
                    aria-pressed={labelFilter === value}
                    onClick={() => setLabelFilter(value)}
                    className={cn(
                      "rounded-full px-3 py-1 text-xs font-medium",
                      labelFilter === value
                        ? "bg-primary text-primary-foreground"
                        : "border border-input hover:bg-accent",
                    )}
                  >
                    {LABEL_TEXT[value](t)}
                  </button>
                ))}
              </div>

              {items.length === 0 ? (
                <EmptyState
                  icon={<Activity className="h-8 w-8 text-muted-foreground" aria-hidden="true" />}
                  title={t("sentimentNoItems")}
                  description={t("sentimentNoItemsHint")}
                />
              ) : (
                <ul className="max-h-[60vh] space-y-2 overflow-y-auto pr-1">
                  {items.map((row) => (
                    <li key={row.item.id}>
                      <SentimentListItemRow
                        row={row}
                        isSelected={row.item.id === selectedId}
                        onSelect={() => setSelectedId(row.item.id)}
                      />
                    </li>
                  ))}
                </ul>
              )}
            </section>

            <section aria-label={t("sentimentRationale")} className="min-h-0">
              {selected ? (
                <SentimentDetailPanel
                  itemId={selected.item.id}
                  onRequestDismiss={() => setPendingDismiss(selected.item.id)}
                />
              ) : (
                <div className="flex h-full min-h-[240px] items-center justify-center rounded-lg border border-dashed text-sm text-muted-foreground">
                  {t("sentimentNoSelection")}
                </div>
              )}
            </section>
          </div>
        </>
      )}

      <ConfirmDialog
        isOpen={pendingDismiss !== null}
        title={t("sentimentDismiss")}
        message={t("sentimentDismissConfirm")}
        confirmLabel={t("sentimentDismiss")}
        isConfirming={dismissMutation.isPending}
        onConfirm={async () => {
          if (pendingDismiss) {
            await dismissMutation.mutateAsync(pendingDismiss);
            setSelectedId(null);
          }
          setPendingDismiss(null);
        }}
        onClose={() => setPendingDismiss(null)}
      />
    </PageContainer>
  );
}
