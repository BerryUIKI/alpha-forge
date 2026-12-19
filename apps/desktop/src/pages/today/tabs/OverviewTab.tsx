/**
 * OverviewTab Component
 *
 * Dashboard overview: stat cards row + holdings/activity two-column layout.
 * Wired to real desktopApi data via useDashboardData hook.
 *
 * @version GUI-E2
 */

import { useState } from "react";
import { Link } from "react-router-dom";
import {
  useDashboardSummary,
  useActiveWorkspaceId,
  useDashboardActivity,
} from "../hooks/useDashboardData";
import { DashboardCard, StatCard } from "@/components/ui";
import { ErrorState, EmptyState } from "@/components/common";
import { HoldingsList } from "@/components/portfolio/HoldingsList";
import { ActivityFeed } from "@/components/activity/ActivityFeed";
import { SecFilingFeed } from "../components/SecFilingFeed";
import { CreateWorkspaceDialog } from "@/features/workspace/components/CreateWorkspaceDialog";
import { useActiveWorkspace } from "@/features/workspace/hooks/useActiveWorkspace.context";
import { useLocale } from "@/lib/i18n/useLocale";
import { formatMessage, translate } from "@/lib/i18n/locale";

export function OverviewTab() {
  const { t, locale } = useLocale();
  const workspaceId = useActiveWorkspaceId();
  const { setActiveWorkspace, workspaces } = useActiveWorkspace();
  const [isCreateWorkspaceOpen, setIsCreateWorkspaceOpen] = useState(false);
  const {
    data: summary,
    isLoading: summaryLoading,
    error: summaryError,
    refetch: retrySummary,
    thesisError,
    thesisLoading,
    retryTheses,
  } = useDashboardSummary(workspaceId);
  const {
    data: activity,
    isLoading: activityLoading,
    error: activityError,
    refetch: retryActivity,
  } = useDashboardActivity(workspaceId);

  // Loading state
  if (summaryLoading && activityLoading) {
    return (
      <div className="flex flex-col gap-6">
        <div className="grid grid-cols-1 gap-4 @2xl:grid-cols-3">
          <div className="h-28 animate-pulse rounded-xl bg-muted" />
          <div className="h-28 animate-pulse rounded-xl bg-muted" />
          <div className="h-28 animate-pulse rounded-xl bg-muted" />
        </div>
        <div className="grid grid-cols-1 gap-6 @2xl:grid-cols-2">
          <div className="h-64 animate-pulse rounded-xl bg-muted" />
          <div className="h-64 animate-pulse rounded-xl bg-muted" />
        </div>
      </div>
    );
  }

  const currency = summary?.currency ?? "USD";
  const money = (amount: number, signed = false) =>
    new Intl.NumberFormat(locale, {
      style: "currency",
      currency,
      minimumFractionDigits: signed ? 2 : 0,
      maximumFractionDigits: 2,
      signDisplay: signed ? "always" : "auto",
    }).format(amount);
  const unavailable =
    summaryError || summaryLoading || (summary?.missing?.length && !summary.accountCount);
  // Empty state — a genuine first run, not a backend failure (handled above).
  const hasPortfolioAccounts = (summary?.holdings?.length ?? 0) > 0;
  const hasWorkspace = workspaces.length > 0;

  if (
    !unavailable &&
    !activityLoading &&
    !thesisLoading &&
    !thesisError &&
    !activityError &&
    !activity?.length &&
    !summary?.missing?.length &&
    !summary?.accountCount &&
    !hasPortfolioAccounts &&
    (summary?.activeTheses ?? 0) === 0
  ) {
    return (
      <div className="flex flex-col gap-6">
        <div className="grid grid-cols-1 gap-4 @2xl:grid-cols-3">
          <StatCard label={t("totalPortfolioValue")} value="—" />
          <StatCard label={t("activeTheses")} value="0" />
          <StatCard label={t("unrealizedPL")} value="—" />
        </div>
        <EmptyState
          title={t("noDataYet")}
          description={t("noDashboardDataDescription")}
          action={
            hasWorkspace ? (
              <Link
                to="/research"
                className="inline-flex items-center rounded-md bg-primary px-3 py-2 text-sm font-medium text-primary-foreground hover:bg-primary/90"
              >
                {t("startResearch")}
              </Link>
            ) : (
              <button
                type="button"
                onClick={() => setIsCreateWorkspaceOpen(true)}
                className="inline-flex items-center rounded-md bg-primary px-3 py-2 text-sm font-medium text-primary-foreground hover:bg-primary/90"
              >
                {t("createWorkspace")}
              </button>
            )
          }
        />
        <CreateWorkspaceDialog
          isOpen={isCreateWorkspaceOpen}
          onClose={() => setIsCreateWorkspaceOpen(false)}
          onSuccess={(workspace) => setActiveWorkspace(workspace.id)}
        />
      </div>
    );
  }

  return (
    <div className="flex flex-col gap-6">
      {!!summary?.missing?.length && (
        <div role="alert">
          {t("missingAccounts")} · {summary.missing.join(", ")}{" "}
          <button className="underline" onClick={() => void retrySummary()}>
            {t("retry")}
          </button>
        </div>
      )}
      {summaryError && (
        <ErrorState message={t("failedToLoadDashboardData")} onRetry={() => void retrySummary()} />
      )}
      {thesisError && (
        <ErrorState message={t("failedToLoadDashboardData")} onRetry={() => void retryTheses()} />
      )}
      {!!summary?.estimates?.length && (
        <p role="status">
          {t("estimatedPrices")} · {summary.estimates.join(", ")}
        </p>
      )}
      {!!summary?.earlierPrices?.length && (
        <details>
          <summary className="cursor-pointer">
            {t("earlierPrices")} · {summary.earlierPrices.length}
          </summary>
          {summary.earlierPrices.join(", ")}
        </details>
      )}
      {/* Stats Row */}
      <div className="grid grid-cols-1 gap-4 @2xl:grid-cols-3">
        <StatCard
          label={t("totalPortfolioValue")}
          value={!unavailable && summary ? money(summary.portfolioValue) : "—"}
          change={summary?.portfolioValue ? t("lastUpdatedFromPortfolio") : undefined}
          isPositive
        />
        <StatCard
          label={t("activeTheses")}
          value={thesisLoading || thesisError ? "—" : String(summary?.activeTheses ?? 0)}
          change={
            summary?.activeTheses
              ? formatMessage(
                  summary.activeTheses !== 1
                    ? translate(locale, "activeThesesCount")
                    : translate(locale, "activeThesisCount"),
                  { count: String(summary.activeTheses) },
                )
              : undefined
          }
          isPositive
        />
        <StatCard
          label={t("unrealizedPL")}
          value={
            !unavailable && summary?.unrealizedGain !== undefined
              ? money(summary.unrealizedGain, true)
              : "—"
          }
          change={
            !unavailable && summary?.unrealizedGainPct !== undefined
              ? `${summary.unrealizedGainPct >= 0 ? "+" : ""}${summary.unrealizedGainPct.toFixed(2)}%`
              : undefined
          }
          isPositive={(summary?.unrealizedGain ?? 0) >= 0}
        />
      </div>

      {/* Holdings + Activity */}
      <div className="grid grid-cols-1 gap-6 @2xl:grid-cols-2">
        <DashboardCard
          title={t("topHoldings")}
          action={
            <Link
              to="/portfolio"
              className="text-xs font-medium uppercase tracking-wide text-primary hover:underline"
            >
              {t("viewAll")}
            </Link>
          }
          padded={false}
        >
          <div className="px-4">
            {unavailable ? (
              "—"
            ) : summary?.holdings && summary.holdings.length > 0 ? (
              <HoldingsList holdings={summary.holdings} />
            ) : (
              <p className="py-4 text-center text-sm text-muted-foreground">{t("noHoldingsYet")}</p>
            )}
          </div>
        </DashboardCard>

        <DashboardCard
          title={t("recentActivity")}
          action={
            <Link
              to="/today?tab=activity"
              className="text-xs font-medium uppercase tracking-wide text-primary hover:underline"
            >
              {t("viewAll")}
            </Link>
          }
          padded={false}
        >
          <div className="px-4">
            {activityError && (
              <ErrorState
                message={t("failedToLoadDashboardData")}
                onRetry={() => void retryActivity()}
              />
            )}
            {activityLoading ? (
              <div className="h-20 animate-pulse bg-muted" />
            ) : activity && activity.length > 0 ? (
              <ActivityFeed items={activity.slice(0, 10)} />
            ) : activityError ? null : (
              <p className="py-4 text-center text-sm text-muted-foreground">
                {t("noRecentActivity")}
              </p>
            )}
          </div>
        </DashboardCard>
      </div>

      {/* Intelligence & Ingestion Feed */}
      <SecFilingFeed />
    </div>
  );
}
