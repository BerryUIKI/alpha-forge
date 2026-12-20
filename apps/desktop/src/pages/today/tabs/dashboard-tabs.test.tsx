import "@testing-library/jest-dom";
import { describe, it, expect, vi, beforeEach } from "vitest";
import { render, screen, fireEvent } from "@testing-library/react";
import { type ReactElement } from "react";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { MemoryRouter } from "react-router-dom";
import { LocaleContext } from "@/lib/i18n/locale-context";
import { translate, type MessageKey } from "@/lib/i18n/locale";
import { OverviewTab } from "./OverviewTab";
import { ActivityTab } from "./ActivityTab";

vi.mock("@/pages/today/hooks/useDashboardData", () => ({
  useActiveWorkspaceId: () => "ws-1",
  useDashboardSummary: vi.fn(),
  useDashboardActivity: vi.fn(),
}));

vi.mock("@/features/workspace/hooks/useActiveWorkspace.context", () => ({
  useActiveWorkspaceId: () => "ws-1",
  useActiveWorkspace: () => ({
    workspaceId: "ws-1",
    workspace: { id: "ws-1", name: "Workspace" },
    workspaces: [{ id: "ws-1", name: "Workspace" }],
    isLoading: false,
    setActiveWorkspace: vi.fn(),
  }),
}));

import { useDashboardSummary, useDashboardActivity } from "@/pages/today/hooks/useDashboardData";

function renderTab(Component: () => ReactElement) {
  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false } },
  });
  return render(
    <QueryClientProvider client={queryClient}>
      <MemoryRouter>
        <LocaleContext.Provider
          value={{
            locale: "en",
            setLocale: async () => undefined,
            t: (key: MessageKey) => translate("en", key),
          }}
        >
          <Component />
        </LocaleContext.Provider>
      </MemoryRouter>
    </QueryClientProvider>,
  );
}

beforeEach(() => {
  vi.clearAllMocks();
});

describe("OverviewTab", () => {
  it("shows loading state", () => {
    vi.mocked(useDashboardSummary).mockReturnValue({
      data: undefined,
      isLoading: true,
      error: null,
    } as unknown as ReturnType<typeof useDashboardSummary>);
    vi.mocked(useDashboardActivity).mockReturnValue({
      data: undefined,
      isLoading: true,
      error: null,
    } as unknown as ReturnType<typeof useDashboardActivity>);

    renderTab(OverviewTab);
    const skeletons = document.querySelectorAll(".animate-pulse");
    expect(skeletons.length).toBeGreaterThanOrEqual(3);
  });

  it("shows error state", () => {
    vi.mocked(useDashboardSummary).mockReturnValue({
      data: undefined,
      isLoading: false,
      error: new Error("API error"),
    } as unknown as ReturnType<typeof useDashboardSummary>);
    vi.mocked(useDashboardActivity).mockReturnValue({
      data: undefined,
      isLoading: false,
      error: null,
    } as unknown as ReturnType<typeof useDashboardActivity>);

    renderTab(OverviewTab);
    expect(screen.getByText("Failed to load dashboard data")).toBeInTheDocument();
  });

  it("shows empty state when no accounts and no theses", () => {
    vi.mocked(useDashboardSummary).mockReturnValue({
      data: { portfolioValue: 0, activeTheses: 0, holdings: [] },
      isLoading: false,
      error: null,
    } as unknown as ReturnType<typeof useDashboardSummary>);
    vi.mocked(useDashboardActivity).mockReturnValue({
      data: [],
      isLoading: false,
      error: null,
    } as unknown as ReturnType<typeof useDashboardActivity>);

    renderTab(OverviewTab);
    expect(screen.getByText("No data yet")).toBeInTheDocument();
  });

  it("renders stat cards with data", () => {
    vi.mocked(useDashboardSummary).mockReturnValue({
      data: {
        portfolioValue: 50000,
        activeTheses: 3,
        unrealizedGain: 4250.5,
        unrealizedGainPct: 9.3,
        holdings: [
          {
            id: "h1",
            ticker: "AAPL",
            name: "Apple Inc.",
            sector: "Technology",
            allocation: "25.0%",
            value: "$12,500",
            change: "+2.1%",
            changePositive: true,
          },
        ],
      },
      isLoading: false,
      error: null,
    } as unknown as ReturnType<typeof useDashboardSummary>);
    vi.mocked(useDashboardActivity).mockReturnValue({
      data: [
        {
          id: "a1",
          type: "research",
          title: "Research",
          description: "New analysis",
          timestamp: "12m ago",
        },
      ],
      isLoading: false,
      error: null,
    } as unknown as ReturnType<typeof useDashboardActivity>);

    renderTab(OverviewTab);
    expect(screen.getByText("$50,000")).toBeInTheDocument();
    expect(screen.getByText("3")).toBeInTheDocument();
    expect(screen.getByText("+$4,250.50")).toBeInTheDocument();
    expect(screen.getByText("+9.30%")).toBeInTheDocument();
    expect(screen.getByText("Apple Inc.")).toBeInTheDocument();
    expect(screen.getByText("New analysis")).toBeInTheDocument();
  });

  it("keeps healthy summary and holdings usable while activity fails", () => {
    vi.mocked(useDashboardSummary).mockReturnValue({
      data: {
        portfolioValue: 50000,
        activeTheses: 2,
        unrealizedGain: 100,
        unrealizedGainPct: 1.0,
        holdings: [
          {
            id: "h1",
            ticker: "AAPL",
            name: "Apple Inc.",
            sector: "Technology",
            allocation: "25.0%",
            value: "$12,500",
            change: "+2.1%",
            changePositive: true,
          },
        ],
        accountCount: 1,
        missing: [],
        estimates: [],
        earlierPrices: [],
        currency: "USD",
      },
      isLoading: false,
      error: null,
      refetch: vi.fn(),
    } as unknown as ReturnType<typeof useDashboardSummary>);
    vi.mocked(useDashboardActivity).mockReturnValue({
      data: [],
      isLoading: false,
      error: new Error("activity read failed"),
      refetch: vi.fn(),
    } as unknown as ReturnType<typeof useDashboardActivity>);

    renderTab(OverviewTab);
    // Summary and holdings stay rendered; only the activity card shows the error.
    expect(screen.getByText("$50,000")).toBeInTheDocument();
    expect(screen.getByText("Apple Inc.")).toBeInTheDocument();
    expect(screen.getByText("Failed to load dashboard data")).toBeInTheDocument();
  });

  it("keeps activity visible when only the summary fails", () => {
    vi.mocked(useDashboardSummary).mockReturnValue({
      data: undefined,
      isLoading: false,
      error: new Error("summary read failed"),
      refetch: vi.fn(),
    } as unknown as ReturnType<typeof useDashboardSummary>);
    vi.mocked(useDashboardActivity).mockReturnValue({
      data: [
        {
          id: "a1",
          type: "research",
          title: "Research",
          description: "New analysis",
          timestamp: "12m ago",
        },
      ],
      isLoading: false,
      error: null,
      refetch: vi.fn(),
    } as unknown as ReturnType<typeof useDashboardActivity>);

    renderTab(OverviewTab);
    expect(screen.getByText("New analysis")).toBeInTheDocument();
    expect(screen.getByText("Failed to load dashboard data")).toBeInTheDocument();
  });
});

describe("ActivityTab", () => {
  it("shows loading state", () => {
    vi.mocked(useDashboardActivity).mockReturnValue({
      data: undefined,
      isLoading: true,
      error: null,
    } as unknown as ReturnType<typeof useDashboardActivity>);

    renderTab(ActivityTab);
    const skeletons = document.querySelectorAll(".animate-pulse");
    expect(skeletons.length).toBeGreaterThanOrEqual(3);
  });

  it("shows empty state when no activity", () => {
    vi.mocked(useDashboardActivity).mockReturnValue({
      data: [],
      isLoading: false,
      error: null,
    } as unknown as ReturnType<typeof useDashboardActivity>);

    renderTab(ActivityTab);
    expect(screen.getByText("No recent activity")).toBeInTheDocument();
  });

  it("renders activity items", () => {
    vi.mocked(useDashboardActivity).mockReturnValue({
      data: [
        {
          id: "a1",
          type: "research",
          title: "Research",
          description: "NVDA analysis",
          timestamp: "12m ago",
        },
        {
          id: "a2",
          type: "thesis",
          title: "Thesis",
          description: "Energy thesis",
          timestamp: "2h ago",
        },
      ],
      isLoading: false,
      error: null,
    } as unknown as ReturnType<typeof useDashboardActivity>);

    renderTab(ActivityTab);
    expect(screen.getByText("NVDA analysis")).toBeInTheDocument();
    expect(screen.getByText("Energy thesis")).toBeInTheDocument();
  });

  it("paginates the full activity history without dropping or duplicating entries", () => {
    const rows = Array.from({ length: 35 }, (_, i) => ({
      id: `a${i}`,
      type: "research" as const,
      title: "Research",
      description: `Entry ${i}`,
      timestamp: "1h ago",
    }));
    vi.mocked(useDashboardActivity).mockReturnValue({
      data: rows,
      isLoading: false,
      error: null,
    } as unknown as ReturnType<typeof useDashboardActivity>);

    renderTab(ActivityTab);
    expect(screen.getByText("Entry 0")).toBeInTheDocument();
    expect(screen.queryByText("Entry 30")).not.toBeInTheDocument();

    fireEvent.click(screen.getByRole("button", { name: /Load more/i }));

    expect(screen.getByText("Entry 30")).toBeInTheDocument();
    expect(screen.getByText("Entry 34")).toBeInTheDocument();
    // 35 rows total, first and last page entries appear exactly once.
    expect(screen.getAllByText("Entry 0")).toHaveLength(1);
    expect(screen.getAllByText("Entry 34")).toHaveLength(1);
  });

  it("keeps failed activity read retryable instead of treating it as empty", () => {
    const refetch = vi.fn();
    vi.mocked(useDashboardActivity).mockReturnValue({
      data: [],
      isLoading: false,
      error: new Error("read failed"),
      refetch,
    } as unknown as ReturnType<typeof useDashboardActivity>);

    renderTab(ActivityTab);
    expect(screen.getByText("Failed to load dashboard data")).toBeInTheDocument();
    expect(screen.queryByText("No recent activity")).not.toBeInTheDocument();
    fireEvent.click(screen.getByRole("button", { name: /try again/i }));
    expect(refetch).toHaveBeenCalledTimes(1);
  });
});
