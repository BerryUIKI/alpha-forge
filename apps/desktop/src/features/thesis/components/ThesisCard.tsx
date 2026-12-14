import { useMemo } from "react";
import type { InvestmentThesis, ThesisStatus } from "@/lib/desktop-api/thesis";
import { useLocale } from "@/lib/i18n/useLocale";
import { useThesisEvidence } from "../hooks/useTheses";
import { useListActiveAssets } from "@/features/portfolio/hooks/useFinancialData";

interface ThesisCardProps {
  thesis: InvestmentThesis;
  isSelected?: boolean;
  onSelect: (thesis: InvestmentThesis) => void;
  onQuickTransition?: (thesis: InvestmentThesis, nextStatus: ThesisStatus) => void;
}

export function ThesisCard({ thesis, isSelected, onSelect, onQuickTransition }: ThesisCardProps) {
  const { t } = useLocale();
  const evidenceQuery = useThesisEvidence(thesis.id);
  const activeAssetsQuery = useListActiveAssets();

  const linkedAsset = useMemo(() => {
    if (!thesis.portfolioAssetId) return null;
    return activeAssetsQuery.data?.find((a) => a.id === thesis.portfolioAssetId) ?? null;
  }, [thesis.portfolioAssetId, activeAssetsQuery.data]);

  const evidenceCounts = useMemo(() => {
    const list = evidenceQuery.data ?? [];
    let supporting = 0;
    let contradicting = 0;
    for (const item of list) {
      if (item.direction === "supporting") supporting += 1;
      else if (item.direction === "contradicting") contradicting += 1;
    }
    return { supporting, contradicting };
  }, [evidenceQuery.data]);

  // Conviction is status, not identity: the settled hue for a high-confidence
  // thesis, the caution hue in the middle, the quiet neutral at the bottom. No
  // gradient, and no colour-only signal — the number is always printed beside it.
  const convictionFill = useMemo(() => {
    if (thesis.confidence >= 80) return "bg-success";
    if (thesis.confidence >= 50) return "bg-warning";
    return "bg-muted-foreground";
  }, [thesis.confidence]);
  const convictionText = useMemo(() => {
    if (thesis.confidence >= 80) return "text-success";
    if (thesis.confidence >= 50) return "text-warning";
    return "text-muted-foreground";
  }, [thesis.confidence]);

  // Next logical status in pipeline
  const nextStatus = useMemo<ThesisStatus | null>(() => {
    switch (thesis.status) {
      case "draft":
        return "active";
      case "active":
        return "validating";
      case "validating":
        return "validated";
      default:
        return null;
    }
  }, [thesis.status]);

  const statusLabel = useMemo(() => {
    switch (thesis.status) {
      case "draft":
        return t("statusDraft");
      case "active":
        return t("statusActive");
      case "validating":
        return t("statusValidating");
      case "validated":
        return t("statusValidated");
      case "closed":
        return t("statusClosed");
      default:
        return thesis.status;
    }
  }, [thesis.status, t]);

  return (
    <div
      onClick={() => onSelect(thesis)}
      role="button"
      tabIndex={0}
      onKeyDown={(e) => {
        if (e.key === "Enter" || e.key === " ") {
          e.preventDefault();
          onSelect(thesis);
        }
      }}
      className={`group relative flex flex-col justify-between rounded-panel border p-4 text-left transition-colors cursor-pointer ${
        isSelected
          ? "border-border bg-muted shadow-[inset_2px_0_0_0_var(--primary)]"
          : "border-border bg-card hover:bg-accent"
      }`}
    >
      <div>
        {/* Card Header: Title and Status Badge */}
        <div className="flex items-start justify-between gap-2">
          <div className="flex flex-col gap-1">
            <h3 className="text-sm font-semibold text-foreground tracking-tight line-clamp-2 group-hover:text-primary transition-colors">
              {thesis.title}
            </h3>
            {linkedAsset && (
              <span className="inline-flex items-center gap-1 w-fit rounded bg-primary/15 px-1.5 py-0.5 text-[10px] font-medium text-primary border border-primary/20">
                {linkedAsset.display_code || linkedAsset.instrument_symbol || linkedAsset.name}
              </span>
            )}
          </div>
          <span className="shrink-0 rounded-full border border-border bg-muted px-2 py-0.5 text-[10px] font-medium text-muted-foreground capitalize">
            {statusLabel}
          </span>
        </div>

        {/* Thesis Statement Snippet */}
        <p className="mt-1.5 text-xs text-muted-foreground line-clamp-2 leading-relaxed">
          {thesis.thesis}
        </p>
      </div>

      {/* Conviction Bar */}
      <div className="mt-3.5 space-y-1">
        <div className="flex items-center justify-between text-[11px]">
          <span className="text-muted-foreground">{t("convictionLabel")}</span>
          <span className={`font-mono font-semibold ${convictionText}`}>{thesis.confidence}%</span>
        </div>
        <div className="h-1.5 w-full overflow-hidden rounded-full bg-muted">
          <div
            className={`h-full rounded-full ${convictionFill}`}
            style={{ width: `${thesis.confidence}%` }}
          />
        </div>
      </div>

      {/* Evidence Counters & Footer */}
      <div className="mt-3 pt-3 border-t border-border flex items-center justify-between text-[11px] text-muted-foreground">
        <div className="flex items-center gap-1.5 text-[10px]">
          <span className="rounded bg-success/15 px-1.5 py-0.5 text-success font-medium">
            {evidenceCounts.supporting} pro
          </span>
          <span className="rounded bg-destructive/15 px-1.5 py-0.5 text-destructive font-medium">
            {evidenceCounts.contradicting} contra
          </span>
        </div>

        {nextStatus && onQuickTransition && (
          <button
            type="button"
            onClick={(e) => {
              e.stopPropagation();
              onQuickTransition(thesis, nextStatus);
            }}
            className="flex items-center gap-1 rounded px-1.5 py-0.5 text-[10px] text-primary hover:bg-primary/10 transition-colors"
            title={t("cardQuickAction")}
          >
            <span>→ {nextStatus}</span>
          </button>
        )}
      </div>
    </div>
  );
}
