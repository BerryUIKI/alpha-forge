import { describe, it, expect, vi, beforeEach } from "vitest";
import { renderHook, waitFor } from "@testing-library/react";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import type { PropsWithChildren } from "react";
import { LocaleContext } from "@/lib/i18n/locale-context";
import { translate, type Locale, type MessageKey } from "@/lib/i18n/locale";
import { useDashboardActivity, useDashboardSummary } from "./useDashboardData";

const api = vi.hoisted(() => ({
  agent: { listAgentTasks: vi.fn() },
  research: { listResearchProjects: vi.fn() },
  thesis: { listTheses: vi.fn() },
  financial: { getPortfolioOverview: vi.fn() },
}));
vi.mock("@/lib/desktop-api", () => ({ desktopApi: api }));

beforeEach(() => {
  vi.clearAllMocks();
  api.agent.listAgentTasks.mockResolvedValue([]);
  api.research.listResearchProjects.mockResolvedValue([]);
  api.thesis.listTheses.mockResolvedValue([]);
  api.financial.getPortfolioOverview.mockResolvedValue({ summaries: [], unavailable: [] });
});

function wrap(locale: Locale = "en") {
  const client = new QueryClient({
    defaultOptions: { queries: { retry: false, staleTime: 30000 } },
  });
  return function Wrapper({ children }: PropsWithChildren) {
    return (
      <QueryClientProvider client={client}>
        <LocaleContext.Provider
          value={{
            locale,
            setLocale: async () => undefined,
            t: (key: MessageKey) => translate(locale, key),
          }}
        >
          {children}
        </LocaleContext.Provider>
      </QueryClientProvider>
    );
  };
}

it("retains full chronological history and healthy sources on a partial failure", async () => {
  api.agent.listAgentTasks.mockResolvedValue([
    { id: "old", title: "old", createdAt: "2020-01-01T00:00:00Z" },
  ]);
  api.research.listResearchProjects.mockResolvedValue(
    Array.from({ length: 11 }, (_, i) => ({
      id: String(i),
      title: "project",
      createdAt: new Date(Date.now() - i * 1000).toISOString(),
    })),
  );
  api.thesis.listTheses.mockRejectedValueOnce(new Error("read failed")).mockResolvedValue([]);
  api.financial.getPortfolioOverview.mockResolvedValue({ summaries: [], unavailable: ["EUR"] });
  const { result } = renderHook(
    () => ({ activity: useDashboardActivity("w"), summary: useDashboardSummary("w") }),
    { wrapper: wrap("en") },
  );
  await waitFor(() => expect(result.current.activity.error).toBeTruthy());
  expect(result.current.activity.data).toHaveLength(12);
  expect(result.current.activity.data.at(-1)?.id).toBe("task-old");
  expect(result.current.activity.data[0]?.id).toBe("project-0");
  expect(result.current.summary.data.missing).toEqual(["EUR"]);
  await result.current.activity.refetch();
  await waitFor(() => expect(result.current.activity.error).toBeFalsy());
  expect(api.agent.listAgentTasks).toHaveBeenCalledTimes(1);
  expect(api.thesis.listTheses).toHaveBeenCalledTimes(2);
});

describe("activity ordering", () => {
  it("sorts entries older than 30 days by their original timestamp", async () => {
    const now = Date.now();
    const day = 24 * 60 * 60 * 1000;
    api.agent.listAgentTasks.mockResolvedValue([
      { id: "recent", title: "Recent", createdAt: new Date(now - day).toISOString() },
    ]);
    api.research.listResearchProjects.mockResolvedValue([
      { id: "old", title: "Old project", createdAt: new Date(now - 31 * day).toISOString() },
    ]);
    api.thesis.listTheses.mockResolvedValue([
      { id: "mid", title: "Mid thesis", createdAt: new Date(now - 35 * day).toISOString() },
    ]);

    const { result } = renderHook(() => useDashboardActivity("w"), { wrapper: wrap("en") });
    await waitFor(() => expect(result.current.data).toHaveLength(3));
    expect(result.current.data.map((item) => item.id)).toEqual([
      "task-recent",
      "project-old",
      "thesis-mid",
    ]);
  });

  it("breaks timestamp ties deterministically by id", async () => {
    const stamp = new Date(Date.now() - 2 * 60 * 60 * 1000).toISOString();
    api.agent.listAgentTasks.mockResolvedValue([
      { id: "b-task", title: "B", createdAt: stamp },
      { id: "a-task", title: "A", createdAt: stamp },
    ]);

    const { result } = renderHook(() => useDashboardActivity("w"), { wrapper: wrap("en") });
    await waitFor(() => expect(result.current.data).toHaveLength(2));
    expect(result.current.data.map((item) => item.id)).toEqual(["task-a-task", "task-b-task"]);
  });
});

describe("localization and currency presentation", () => {
  it("localizes activity labels and relative times per locale without changing ordering", async () => {
    api.research.listResearchProjects.mockResolvedValue([
      { id: "p1", title: "Project", createdAt: new Date(Date.now() - 2 * 60 * 60 * 1000).toISOString() },
    ]);

    const en = renderHook(() => useDashboardActivity("w"), { wrapper: wrap("en") });
    await waitFor(() => expect(en.result.current.data).toHaveLength(1));
    expect(en.result.current.data[0]?.title).toBe("Research");
    expect(en.result.current.data[0]?.timestamp).toMatch(/2 hours ago/i);

    const zh = renderHook(() => useDashboardActivity("w"), { wrapper: wrap("zh-CN") });
    await waitFor(() => expect(zh.result.current.data).toHaveLength(1));
    expect(zh.result.current.data[0]?.title).toBe("研究");
    expect(zh.result.current.data[0]?.timestamp).toContain("2");
    expect(zh.result.current.data[0]?.id).toBe(en.result.current.data[0]?.id);
  });

  it("formats holdings in the portfolio base currency for each locale", async () => {
    api.financial.getPortfolioOverview.mockResolvedValue({
      summaries: [
        {
          base_currency: "EUR",
          total_market_value_base: "1000",
          cash_balance_base: "0",
          total_unrealized_gain_base: "-50",
          total_cost_basis_base: "1050",
          holdings: [
            {
              asset_id: "a1",
              asset_symbol: "SAP",
              asset_name: "SAP SE",
              weight_pct: "100",
              market_value_base: "1000",
              cost_basis_base: "1050",
              unrealized_gain_base: "-50",
            },
          ],
        },
      ],
      unavailable: [],
    });

    const en = renderHook(() => useDashboardSummary("w"), { wrapper: wrap("en") });
    await waitFor(() => expect(en.result.current.data?.holdings).toHaveLength(1));
    expect(en.result.current.data?.currency).toBe("EUR");
    expect(en.result.current.data?.holdings[0]?.value).toMatch(/€1,000/);
    expect(en.result.current.data?.holdings[0]?.change).toBe("-4.8%");
    expect(en.result.current.data?.holdings[0]?.changePositive).toBe(false);

    const zh = renderHook(() => useDashboardSummary("w"), { wrapper: wrap("zh-CN") });
    await waitFor(() => expect(zh.result.current.data?.holdings).toHaveLength(1));
    expect(zh.result.current.data?.holdings[0]?.value).toMatch(/1,000/);
    expect(zh.result.current.data?.holdings[0]?.change).toBe("-4.8%");
  });
});
