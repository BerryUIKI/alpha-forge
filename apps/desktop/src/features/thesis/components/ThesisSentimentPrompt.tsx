// Related-sentiment prompt on the thesis detail surface.
//
// Product rule this component exists to honour (AGENTS.md §15): a sentiment
// score is information, and it must never change `investment_theses.confidence`
// on its own. So this renders counts and a link into the sentiment page — no
// slider prefill, no "apply" action, no derived recommendation.
//
// It is also the only sentiment read the thesis surface performs. The backend
// returns a digest of counts, not scores, so there is nothing here that could be
// mistaken for a verdict on the thesis.

import { Link } from "react-router-dom";
import { Activity, ArrowRight, Link2 } from "lucide-react";
import { useLocale } from "@/lib/i18n/useLocale";
import { formatMessage } from "@/lib/i18n/locale";
import { useSentimentAssetDigest } from "@/features/sentiment/hooks/useSentiment";

/** Window used for the "new in the last N days" line. */
const RECENT_WINDOW_DAYS = 7;

interface ThesisSentimentPromptProps {
  workspaceId: string;
  /** Canonical asset id taken from `thesis.portfolioAssetId`. */
  assetId: string;
}

/** RFC 3339 timestamp `days` before now, so the backend owns the comparison. */
function isoDaysAgo(days: number): string {
  return new Date(Date.now() - days * 24 * 60 * 60 * 1000).toISOString();
}

function formatDateTime(value: string): string {
  const date = new Date(value);
  if (Number.isNaN(date.getTime())) return value;
  return date.toLocaleString();
}

export function ThesisSentimentPrompt({ workspaceId, assetId }: ThesisSentimentPromptProps) {
  const { t } = useLocale();
  const digestQuery = useSentimentAssetDigest(workspaceId, assetId, isoDaysAgo(RECENT_WINDOW_DAYS));
  const digest = digestQuery.data;

  return (
    <section
      aria-label={t("thesisSentimentTitle")}
      className="rounded-lg border bg-muted/30 p-3"
    >
      <div className="flex items-center justify-between gap-2">
        <h4 className="flex items-center gap-1.5 text-sm font-semibold">
          <Activity className="h-4 w-4 text-primary" aria-hidden="true" />
          {t("thesisSentimentTitle")}
        </h4>
        <Link
          to={`/sentiment?assetId=${encodeURIComponent(assetId)}`}
          className="inline-flex items-center gap-1 text-xs text-primary hover:underline"
        >
          {t("thesisSentimentView")}
          <ArrowRight className="h-3 w-3" aria-hidden="true" />
        </Link>
      </div>

      <p className="mt-1 text-[11px] text-muted-foreground">
        {t("thesisSentimentDescription")}
      </p>

      {digestQuery.isLoading ? (
        <p role="status" className="mt-2 text-xs text-muted-foreground">
          {t("loading")}
        </p>
      ) : digestQuery.error ? (
        <p role="alert" className="mt-2 text-xs text-destructive">
          {t("thesisSentimentLoadFailed")}
        </p>
      ) : !digest || digest.total === 0 ? (
        <p className="mt-2 text-xs text-muted-foreground">{t("thesisSentimentEmpty")}</p>
      ) : (
        <div className="mt-2 space-y-1 text-xs">
          <p className="font-medium">
            {formatMessage(t("thesisSentimentTotal"), { total: String(digest.total) })}
          </p>
          <p className="text-muted-foreground">
            {formatMessage(t("thesisSentimentBreakdown"), {
              positive: String(digest.positive),
              neutral: String(digest.neutral),
              negative: String(digest.negative),
            })}
          </p>
          {digest.recent > 0 && (
            <p className="text-muted-foreground">
              {formatMessage(t("thesisSentimentRecent"), {
                count: String(digest.recent),
                days: String(RECENT_WINDOW_DAYS),
              })}
            </p>
          )}
          {digest.unscored > 0 && (
            <p className="text-muted-foreground">
              {formatMessage(t("thesisSentimentUnscored"), { count: String(digest.unscored) })}
            </p>
          )}
          {digest.latestRetrievedAt && (
            <p className="text-muted-foreground">
              {formatMessage(t("thesisSentimentLatest"), {
                time: formatDateTime(digest.latestRetrievedAt),
              })}
            </p>
          )}
          <p className="flex items-start gap-1 border-t pt-1.5 text-[11px] text-muted-foreground">
            <Link2 className="mt-0.5 h-3 w-3 shrink-0" aria-hidden="true" />
            {t("thesisSentimentDisclosure")}
          </p>
        </div>
      )}
    </section>
  );
}
