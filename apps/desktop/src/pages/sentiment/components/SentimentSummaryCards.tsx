// Summary cards for the sentiment page.

import { useLocale } from "@/lib/i18n/useLocale";
import type { SentimentSummary } from "@/lib/desktop-api/sentiment";

interface SentimentSummaryCardsProps {
  summary: SentimentSummary;
}

function Card({
  label,
  value,
  tone,
}: {
  label: string;
  value: number;
  tone?: "positive" | "negative" | "neutral" | "muted";
}) {
  const toneClass =
    tone === "positive"
      ? "text-emerald-600 dark:text-emerald-400"
      : tone === "negative"
        ? "text-rose-600 dark:text-rose-400"
        : tone === "neutral"
          ? "text-slate-600 dark:text-slate-300"
          : "";
  return (
    <div className="rounded-lg border bg-card p-4 shadow-sm">
      <dt className="text-xs font-medium uppercase tracking-wide text-muted-foreground">
        {label}
      </dt>
      <dd className={`mt-1 text-2xl font-semibold tabular-nums ${toneClass}`}>{value}</dd>
    </div>
  );
}

export function SentimentSummaryCards({ summary }: SentimentSummaryCardsProps) {
  const { t } = useLocale();
  return (
    <dl className="grid grid-cols-2 gap-3 sm:grid-cols-3 lg:grid-cols-6">
      <Card label={t("sentimentTotal")} value={summary.total} />
      <Card label={t("sentimentPositive")} value={summary.positive} tone="positive" />
      <Card label={t("sentimentNegative")} value={summary.negative} tone="negative" />
      <Card label={t("sentimentNeutral")} value={summary.neutral} tone="neutral" />
      <Card label={t("sentimentUnscored")} value={summary.unscored} tone="muted" />
      <Card label={t("sentimentToday")} value={summary.today} />
    </dl>
  );
}
