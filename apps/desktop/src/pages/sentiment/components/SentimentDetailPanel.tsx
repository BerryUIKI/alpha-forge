// Detail panel for one sentiment item.
//
// Shows provenance (source, timestamps), every score with its rationale, and
// the linked instruments. Nothing here mutates a thesis.

import { ExternalLink, Link2, RefreshCw, Trash2 } from "lucide-react";
import { ErrorState } from "@/components/common/ErrorState";
import { LoadingSpinner } from "@/components/common/LoadingSpinner";
import { useLocale } from "@/lib/i18n/useLocale";
import { useRescoreSentimentItem, useSentimentItem } from "@/features/sentiment/hooks/useSentiment";

interface SentimentDetailPanelProps {
  itemId: string;
  onRequestDismiss: () => void;
}

function formatDateTime(value: string): string {
  const date = new Date(value);
  if (Number.isNaN(date.getTime())) return value;
  return date.toLocaleString();
}

export function SentimentDetailPanel({ itemId, onRequestDismiss }: SentimentDetailPanelProps) {
  const { t } = useLocale();
  const detailQuery = useSentimentItem(itemId);
  const rescoreMutation = useRescoreSentimentItem(
    detailQuery.data?.item.workspaceId ?? "",
  );

  if (detailQuery.isLoading) return <LoadingSpinner />;

  if (detailQuery.error || !detailQuery.data) {
    return (
      <ErrorState
        title={t("sentimentLoadFailed")}
        message={t("sentimentLoadFailed")}
        onRetry={() => void detailQuery.refetch()}
      />
    );
  }

  const { item, scores, assetIds } = detailQuery.data;
  const primary = scores[0] ?? null;

  return (
    <article className="flex h-full flex-col gap-4 overflow-y-auto rounded-lg border bg-card p-4 shadow-sm">
      <header className="space-y-2">
        <div className="flex items-start justify-between gap-3">
          <h2 className="text-lg font-semibold leading-snug">{item.title}</h2>
          <div className="flex shrink-0 gap-1">
            <button
              type="button"
              onClick={() => rescoreMutation.mutate(item.id)}
              disabled={rescoreMutation.isPending}
              title={t("sentimentRescore")}
              aria-label={t("sentimentRescore")}
              className="rounded-md border border-input p-2 hover:bg-accent disabled:opacity-50"
            >
              <RefreshCw
                className={`h-4 w-4 ${rescoreMutation.isPending ? "animate-spin" : ""}`}
                aria-hidden="true"
              />
            </button>
            <button
              type="button"
              onClick={onRequestDismiss}
              title={t("sentimentDismiss")}
              aria-label={t("sentimentDismiss")}
              className="rounded-md border border-input p-2 hover:bg-accent"
            >
              <Trash2 className="h-4 w-4" aria-hidden="true" />
            </button>
          </div>
        </div>

        <dl className="grid grid-cols-2 gap-x-4 gap-y-1 text-xs text-muted-foreground">
          <div className="flex gap-1">
            <dt className="font-medium">{t("sentimentSource")}:</dt>
            <dd>{item.sourceKind}</dd>
          </div>
          <div className="flex gap-1">
            <dt className="font-medium">{t("sentimentLanguage")}:</dt>
            <dd>{item.language}</dd>
          </div>
          <div className="flex gap-1">
            <dt className="font-medium">{t("sentimentPublished")}:</dt>
            <dd>{item.publishedAt ? formatDateTime(item.publishedAt) : "—"}</dd>
          </div>
          <div className="flex gap-1">
            <dt className="font-medium">{t("sentimentRetrieved")}:</dt>
            <dd>{formatDateTime(item.retrievedAt)}</dd>
          </div>
        </dl>

        {item.url && (
          <a
            href={item.url}
            target="_blank"
            rel="noreferrer noopener"
            className="inline-flex items-center gap-1 text-xs text-primary hover:underline"
          >
            <ExternalLink className="h-3 w-3" aria-hidden="true" />
            {item.url}
          </a>
        )}
      </header>

      {primary ? (
        <section
          aria-label={t("sentimentRationale")}
          className="rounded-md border bg-muted/40 p-3"
        >
          <div className="flex items-center justify-between text-xs font-medium">
            <span>
              {t("sentimentEngine")}: {primary.engine}
              {primary.modelId ? ` · ${t("sentimentModel")}: ${primary.modelId}` : ""}
            </span>
            <span className="tabular-nums">
              {t("sentimentConfidence")} {primary.confidence}
            </span>
          </div>
          <p className="mt-2 text-sm">{primary.rationale}</p>
          <p className="mt-3 border-t pt-2 text-[11px] text-muted-foreground">
            {t("sentimentScoreDisclosure")}
          </p>
        </section>
      ) : (
        <p className="rounded-md border border-dashed p-3 text-sm text-muted-foreground">
          {t("sentimentUnscored")}
        </p>
      )}

      {scores.length > 1 && (
        <section aria-label={t("sentimentEngine")} className="space-y-1">
          {scores.slice(1).map((score) => (
            <div key={score.id} className="rounded border p-2 text-xs">
              <span className="font-medium">
                {score.engine} · {score.label} · {score.confidence}
              </span>
              <p className="mt-1 text-muted-foreground">{score.rationale}</p>
            </div>
          ))}
        </section>
      )}

      <section aria-label={t("sentimentLinkedAssets")} className="space-y-2">
        <h3 className="text-xs font-medium uppercase tracking-wide text-muted-foreground">
          {t("sentimentLinkedAssets")}
        </h3>
        {assetIds.length === 0 ? (
          <p className="text-xs text-muted-foreground">{t("sentimentNoSelection")}</p>
        ) : (
          <ul className="flex flex-wrap gap-1">
            {assetIds.map((assetId) => (
              <li
                key={assetId}
                className="inline-flex items-center gap-1 rounded-full bg-muted px-2 py-0.5 text-[11px]"
              >
                <Link2 className="h-3 w-3" aria-hidden="true" />
                {assetId}
              </li>
            ))}
          </ul>
        )}
      </section>

      {item.content && (
        <section aria-label="content" className="space-y-1">
          <h3 className="text-xs font-medium uppercase tracking-wide text-muted-foreground">
            {t("sentimentSource")}
          </h3>
          <p className="whitespace-pre-wrap text-sm leading-relaxed">{item.content}</p>
        </section>
      )}
    </article>
  );
}
