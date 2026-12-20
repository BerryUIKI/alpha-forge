/**
 * useDashboardData Hook
 *
 * Aggregates data from multiple desktopApi sources for the dashboard tabs.
 * Combines portfolio, thesis, agent, and research data into a single view model.
 *
 * @version GUI-E2
 */

import { useLocale } from "@/lib/i18n/useLocale";
import { financialKeys } from "@/features/portfolio/hooks/useFinancialData";
import { useTheses } from "@/features/thesis/hooks/useTheses";
import { useQuery } from "@tanstack/react-query";
import { desktopApi } from "@/lib/desktop-api";
import { useActiveWorkspaceId as useActiveWorkspaceIdFromContext } from "@/features/workspace/hooks/useActiveWorkspace.context";
import type { Holding } from "@/components/portfolio/HoldingsList";
import type { ActivityItem } from "@/components/activity/ActivityFeed";

/**
 * Returns the active research workspace from the global context (ADR-0008).
 * Re-exported here so dashboard tabs keep importing from this module.
 */
export function useActiveWorkspaceId(): string {
  return useActiveWorkspaceIdFromContext();
}

/**
 * Hook to fetch dashboard summary data.
 * Returns portfolio value, active theses count, and top holdings.
 *
 * The portfolio overview is the global dimension (ADR-0008): holdings are
 * aggregated from the canonical `accounts` model across every workspace,
 * while the thesis count follows the active workspace.
 */
export function useDashboardSummary(workspaceId: string) {
  const { locale } = useLocale();
  const theses = useTheses(workspaceId);
  const day = new Date().toISOString().slice(0, 10);
  const query = useQuery({
    queryKey: [...financialKeys.allHoldings(day), "overview"],
    queryFn: () => desktopApi.financial.getPortfolioOverview(day),
  });
  const summaries = query.data?.summaries ?? [];
  const activeTheses = theses.data?.filter(
    (t) => t.status === "draft" || t.status === "active",
  ).length;
  const currency = summaries[0]?.base_currency ?? "USD";
  const money = new Intl.NumberFormat(locale, {
    style: "currency",
    currency,
    minimumFractionDigits: 0,
  });
  // Build top holdings from global holdings (largest market value first)
  const allHoldings = summaries.flatMap((summary) => summary.holdings);
  allHoldings.sort((a, b) => parseFloat(b.market_value_base) - parseFloat(a.market_value_base));
  const holdings: Holding[] = allHoldings.slice(0, 5).map((holding, idx) => {
    const uGain = parseFloat(holding.unrealized_gain_base || "0");
    const cost = parseFloat(holding.cost_basis_base || "0");
    const pct = cost > 0 ? (uGain / cost) * 100 : 0;
    return {
      id: `holding-${idx}`,
      ticker: holding.asset_symbol ?? "—",
      name: holding.asset_name ?? holding.asset_symbol ?? "—",
      sector: "—",
      allocation: `${parseFloat(holding.weight_pct || "0").toFixed(1)}%`,
      value: money.format(Number(holding.market_value_base)),
      change: cost > 0 ? `${pct >= 0 ? "+" : ""}${pct.toFixed(1)}%` : "—",
      changePositive: uGain >= 0,
    };
  });

  // Total portfolio value across all accounts (base currency)
  const portfolioValue = summaries.reduce(
    (sum, summary) =>
      sum + Number(summary.total_market_value_base) + Number(summary.cash_balance_base ?? 0),
    0,
  );

  const totalUnrealizedGain = summaries.reduce(
    (sum, summary) => sum + parseFloat(summary.total_unrealized_gain_base || "0"),
    0,
  );

  const totalCostBasis = summaries.reduce(
    (sum, summary) => sum + parseFloat(summary.total_cost_basis_base || "0"),
    0,
  );

  const unrealizedGainPct = totalCostBasis > 0 ? (totalUnrealizedGain / totalCostBasis) * 100 : 0;

  return {
    ...query,
    thesisError: theses.error,
    thesisLoading: theses.isLoading,
    retryTheses: theses.refetch,
    data: {
      portfolioValue,
      activeTheses,
      holdings,
      unrealizedGain: totalUnrealizedGain,
      unrealizedGainPct,
      totalCostBasis,
      currency,
      accountCount: summaries.length,
      missing: query.data?.unavailable ?? [],
      estimates: allHoldings
        .filter((h) => h.price_date === null)
        .map((h) => h.asset_symbol ?? h.asset_id),
      earlierPrices: Array.from(
        new Set(
          allHoldings
            .filter((h) => h.price_date && h.price_date < day)
            .map((h) => `${h.asset_symbol ?? h.asset_id} (${h.price_date})`),
        ),
      ),
    },
  };
}

export function useDashboardActivity(workspaceId: string) {
  const { locale, t } = useLocale();
  const enabled = Boolean(workspaceId);
  const tasks = useQuery({
    queryKey: ["agent", "tasks", workspaceId],
    queryFn: () => desktopApi.agent.listAgentTasks(workspaceId),
    enabled,
  });
  const projects = useQuery({
    queryKey: ["research", "projects", workspaceId],
    queryFn: () => desktopApi.research.listResearchProjects(workspaceId),
    enabled,
  });
  const theses = useTheses(workspaceId);
  const sources = [tasks, projects, theses];
  const entries: ActivityItem[] = [];
  function add(
    kind: "task" | "project" | "thesis",
    rows: readonly { id: string; title: string; createdAt: string }[],
  ) {
    for (const row of rows)
      entries.push({
        id: kind + "-" + row.id,
        type: kind === "thesis" ? "thesis" : "research",
        title: t(kind === "thesis" ? "thesisFeature" : "research"),
        description: row.title,
        timestamp: row.createdAt,
      });
  }
  add("task", tasks.data ?? []);
  add("project", projects.data ?? []);
  add("thesis", theses.data ?? []);
  const relative = new Intl.RelativeTimeFormat(locale, { numeric: "auto" });
  const now = Date.now();
  const data = entries
    .sort((a, b) => Date.parse(b.timestamp) - Date.parse(a.timestamp) || a.id.localeCompare(b.id))
    .map((item) => {
      const minutes = Math.trunc((Date.parse(item.timestamp) - now) / 60000);
      const hours = Math.trunc(minutes / 60);
      const days = Math.trunc(hours / 24);
      return {
        ...item,
        timestamp: days
          ? relative.format(days, "day")
          : hours
            ? relative.format(hours, "hour")
            : relative.format(minutes, "minute"),
      };
    });
  return {
    data,
    isLoading: sources.some((q) => q.isLoading) && !data.length,
    error: sources.find((q) => q.error)?.error,
    refetch: () => Promise.all(sources.filter((q) => q.error).map((q) => q.refetch())),
  };
}
