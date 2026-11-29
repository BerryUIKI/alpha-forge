// One row in the sentiment list.

import { ArrowDownRight, ArrowUpRight, Minus } from "lucide-react";
import { useLocale } from "@/lib/i18n/useLocale";
import { cn } from "@/lib/utils";
import type { SentimentListItem, SentimentLabel } from "@/lib/desktop-api/sentiment";

interface SentimentListItemRowProps {
  row: SentimentListItem;
  isSelected: boolean;
  onSelect: () => void;
}

const LABEL_STYLES: Record<SentimentLabel, string> = {
  positive: "bg-emerald-500/15 text-emerald-700 dark:text-emerald-300",
  negative: "bg-rose-500/15 text-rose-700 dark:text-rose-300",
  neutral: "bg-slate-500/15 text-slate-700 dark:text-slate-300",
};

function LabelIcon({ label }: { label: SentimentLabel }) {
  if (label === "positive") return <ArrowUpRight className="h-3 w-3" aria-hidden="true" />;
  if (label === "negative") return <ArrowDownRight className="h-3 w-3" aria-hidden="true" />;
  return <Minus className="h-3 w-3" aria-hidden="true" />;
}

function formatDate(value: string): string {
  const date = new Date(value);
  if (Number.isNaN(date.getTime())) return value;
  return date.toLocaleDateString();
}

export function SentimentListItemRow({
  row,
  isSelected,
  onSelect,
}: SentimentListItemRowProps) {
  const { t } = useLocale();
  const label = row.score?.label ?? null;

  return (
    <button
      type="button"
      onClick={onSelect}
      aria-current={isSelected ? "true" : undefined}
      className={cn(
        "w-full rounded-lg border p-3 text-left transition-colors hover:bg-accent",
        isSelected ? "border-primary bg-accent" : "bg-card",
      )}
    >
      <div className="flex items-start justify-between gap-2">
        <p className="line-clamp-2 text-sm font-medium">{row.item.title}</p>
        {label ? (
          <span
            className={cn(
              "inline-flex shrink-0 items-center gap-1 rounded-full px-2 py-0.5 text-[11px] font-medium",
              LABEL_STYLES[label],
            )}
            title={row.score?.rationale ?? undefined}
          >
            <LabelIcon label={label} />
            {label === "positive"
              ? t("sentimentPositive")
              : label === "negative"
                ? t("sentimentNegative")
                : t("sentimentNeutral")}
          </span>
        ) : (
          <span className="shrink-0 rounded-full bg-muted px-2 py-0.5 text-[11px] text-muted-foreground">
            {t("sentimentUnscored")}
          </span>
        )}
      </div>

      {row.item.snippet && (
        <p className="mt-1 line-clamp-2 text-xs text-muted-foreground">{row.item.snippet}</p>
      )}

      <div className="mt-2 flex items-center gap-2 text-[11px] text-muted-foreground">
        <span className="uppercase tracking-wide">{row.item.sourceKind}</span>
        <span aria-hidden="true">·</span>
        <span>{formatDate(row.item.publishedAt ?? row.item.retrievedAt)}</span>
        {row.score && (
          <>
            <span aria-hidden="true">·</span>
            <span>
              {t("sentimentConfidence")} {row.score.confidence}
            </span>
          </>
        )}
        <span className="ml-auto uppercase">{row.item.language}</span>
      </div>
    </button>
  );
}
