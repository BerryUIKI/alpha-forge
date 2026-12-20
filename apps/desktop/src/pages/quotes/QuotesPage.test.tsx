import { describe, it, expect, vi, beforeEach } from "vitest";
import { render, screen, fireEvent, waitFor } from "@testing-library/react";
import { BrowserRouter } from "react-router-dom";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { QuotesPage } from "./QuotesPage";
import { desktopApi } from "@/lib/desktop-api";

const financialMock = vi.hoisted(() => ({
  listActiveQuoteSummaries: vi.fn().mockResolvedValue([]),
  listActiveAssets: vi.fn(),
  listQuotesForAsset: vi.fn(),
  refreshAllActiveQuotes: vi.fn(),
  refreshAssetQuote: vi.fn(),
}));

const thesisMock = vi.hoisted(() => ({
  listTheses: vi.fn(),
}));

vi.mock("@/lib/desktop-api", () => ({
  desktopApi: {
    financial: financialMock,
    thesis: thesisMock,
  },
}));

vi.mock("@/features/workspace/hooks/useActiveWorkspace.context", () => ({
  useActiveWorkspaceId: () => "ws-test-1",
}));

function asset(id: string, displayCode: string) {
  return {
    id,
    kind: "investment" as const,
    name: `${displayCode} Inc.`,
    display_code: displayCode,
    notes: null,
    metadata: null,
    is_active: true,
    quote_mode: "market" as const,
    quote_ccy: "USD",
    instrument_type: "equity" as const,
    instrument_symbol: displayCode,
    instrument_exchange_mic: "XNAS",
    instrument_key: `${displayCode}.XNAS`,
    provider_config: null,
    created_at: "2026-01-01T00:00:00Z",
    updated_at: "2026-01-01T00:00:00Z",
  };
}

describe("QuotesPage", () => {
  let queryClient: QueryClient;

  beforeEach(() => {
    vi.clearAllMocks();
    queryClient = new QueryClient({
      defaultOptions: {
        queries: { retry: false },
      },
    });

    vi.mocked(desktopApi.thesis.listTheses).mockResolvedValue([]);
  });

  it("renders empty state when no active assets exist", async () => {
    vi.mocked(desktopApi.financial.listActiveAssets).mockResolvedValue([]);

    render(
      <QueryClientProvider client={queryClient}>
        <BrowserRouter>
          <QuotesPage />
        </BrowserRouter>
      </QueryClientProvider>,
    );

    expect(await screen.findByText(/Market Quotes|行情看板/i)).toBeInTheDocument();
    expect(await screen.findByText(/No Active Assets|暂无活跃资产标的/i)).toBeInTheDocument();
  });

  it("renders active asset cards and quote details", async () => {
    const mockAssets = [
      {
        id: "asset-1",
        kind: "investment" as const,
        name: "Apple Inc.",
        display_code: "AAPL",
        notes: null,
        metadata: null,
        is_active: true,
        quote_mode: "manual" as const,
        quote_ccy: "USD",
        instrument_type: "equity" as const,
        instrument_symbol: "AAPL",
        instrument_exchange_mic: "XNAS",
        instrument_key: "AAPL.XNAS",
        provider_config: null,
        created_at: "2026-01-01T00:00:00Z",
        updated_at: "2026-01-01T00:00:00Z",
      },
    ];

    const mockQuotes = [
      {
        id: "quote-1",
        asset_id: "asset-1",
        day: "2026-10-03",
        source: "mock",
        open: "220.00",
        high: "225.00",
        low: "219.50",
        close: "121.00",
        adjclose: "224.50",
        volume: "50000000",
        currency: "USD",
        notes: null,
        created_at: "2026-10-03T20:00:00Z",
        timestamp: "2026-10-03T20:00:00Z",
      },
    ];

    financialMock.listActiveAssets.mockResolvedValue(mockAssets);
    financialMock.listActiveQuoteSummaries.mockResolvedValueOnce([
      mockQuotes[0],
      { ...mockQuotes[0], day: "2026-10-02", close: "110" },
    ]);
    financialMock.listQuotesForAsset.mockResolvedValue(mockQuotes);

    render(
      <QueryClientProvider client={queryClient}>
        <BrowserRouter>
          <QuotesPage />
        </BrowserRouter>
      </QueryClientProvider>,
    );

    expect(await screen.findByText("AAPL")).toBeInTheDocument();
    expect(await screen.findByText("Apple Inc.")).toBeInTheDocument();
    const prices = await screen.findAllByText("121.00");
    expect(await screen.findByText("10.00%")).toBeInTheDocument();
    expect(prices.length).toBeGreaterThan(0);
    expect(screen.getByRole("button", { name: "AAPL" })).toHaveAttribute("aria-pressed", "true");
    expect(financialMock.listActiveQuoteSummaries).toHaveBeenCalledTimes(1);
    expect(financialMock.listQuotesForAsset).toHaveBeenCalledTimes(1);
  });

  it("triggers refreshAllActiveQuotes when clicking refresh all button", async () => {
    const mockAssets = [
      {
        id: "asset-1",
        kind: "investment" as const,
        name: "Apple Inc.",
        display_code: "AAPL",
        notes: null,
        metadata: null,
        is_active: true,
        quote_mode: "manual" as const,
        quote_ccy: "USD",
        instrument_type: "equity" as const,
        instrument_symbol: "AAPL",
        instrument_exchange_mic: "XNAS",
        instrument_key: "AAPL.XNAS",
        provider_config: null,
        created_at: "2026-01-01T00:00:00Z",
        updated_at: "2026-01-01T00:00:00Z",
      },
    ];

    financialMock.listActiveAssets.mockResolvedValue(mockAssets);
    financialMock.listQuotesForAsset.mockResolvedValue([]);
    financialMock.refreshAllActiveQuotes.mockResolvedValue([]);

    render(
      <QueryClientProvider client={queryClient}>
        <BrowserRouter>
          <QuotesPage />
        </BrowserRouter>
      </QueryClientProvider>,
    );

    // Wait for asset query to settle so button is enabled
    expect(await screen.findByText("AAPL")).toBeInTheDocument();

    const refreshBtn = screen.getByRole("button", {
      name: /Refresh All Quotes|刷新全量行情/i,
    });
    expect(refreshBtn).not.toBeDisabled();
    fireEvent.click(refreshBtn);

    await waitFor(() => {
      expect(financialMock.refreshAllActiveQuotes).toHaveBeenCalledTimes(1);
    });
  });

  it("reports partial refresh failures and retries only failed assets", async () => {
    financialMock.listActiveAssets.mockResolvedValue([
      { ...asset("asset-1", "AAPL"), quote_mode: "market" },
      { ...asset("asset-2", "MSFT"), quote_mode: "market" },
    ]);
    financialMock.listActiveQuoteSummaries.mockResolvedValue([]);
    financialMock.listQuotesForAsset.mockResolvedValue([]);
    financialMock.refreshAssetQuote.mockResolvedValue(null);
    financialMock.refreshAllActiveQuotes
      .mockResolvedValueOnce([
        { assetId: "asset-1", status: "refreshed", quote: null, error: null },
        { assetId: "asset-2", status: "failed", quote: null, error: "provider unavailable" },
      ])
      .mockResolvedValueOnce([
        { assetId: "asset-2", status: "refreshed", quote: null, error: null },
      ]);

    render(
      <QueryClientProvider client={queryClient}>
        <BrowserRouter>
          <QuotesPage />
        </BrowserRouter>
      </QueryClientProvider>,
    );

    expect(await screen.findByText("AAPL")).toBeInTheDocument();
    fireEvent.click(screen.getByRole("button", { name: /Refresh All Quotes|刷新全量行情/i }));

    expect(await screen.findByText(/Updated 1\/2 quotes|已更新 1\/2 条行情/i)).toBeInTheDocument();
    expect(screen.getByRole("alert")).toHaveTextContent(/Quote refresh failed|未能更新行情/i);

    const retry = await screen.findByRole("button", { name: /Retry failed \(1\)|重试失败项（1）/ });
    fireEvent.click(retry);

    await waitFor(() =>
      expect(financialMock.refreshAllActiveQuotes).toHaveBeenLastCalledWith(["asset-2"]),
    );
    expect(
      await screen.findByText(/Updated 1\/1 quotes|已更新 1\/1 条行情/i),
    ).toBeInTheDocument();
  });

  it("reports a total refresh failure instead of an empty success", async () => {
    financialMock.listActiveAssets.mockResolvedValue([
      { ...asset("asset-1", "AAPL"), quote_mode: "market" },
    ]);
    financialMock.listActiveQuoteSummaries.mockResolvedValue([]);
    financialMock.listQuotesForAsset.mockResolvedValue([]);
    financialMock.refreshAllActiveQuotes.mockResolvedValue([
      { assetId: "asset-1", status: "failed", quote: null, error: "provider unavailable" },
    ]);

    render(
      <QueryClientProvider client={queryClient}>
        <BrowserRouter>
          <QuotesPage />
        </BrowserRouter>
      </QueryClientProvider>,
    );

    expect(await screen.findByText("AAPL")).toBeInTheDocument();
    fireEvent.click(screen.getByRole("button", { name: /Refresh All Quotes|刷新全量行情/i }));

    expect(await screen.findByText(/All quote refreshes failed \(1\)|全部行情刷新失败（1 项）/)).toBeInTheDocument();
    expect(screen.queryByText(/Updated 0\/1|已更新 0\/1/)).not.toBeInTheDocument();
  });

  it("allows switching between chart view and table view", async () => {
    const mockAssets = [
      {
        id: "asset-1",
        kind: "investment" as const,
        name: "Apple Inc.",
        display_code: "AAPL",
        notes: null,
        metadata: null,
        is_active: true,
        quote_mode: "manual" as const,
        quote_ccy: "USD",
        instrument_type: "equity" as const,
        instrument_symbol: "AAPL",
        instrument_exchange_mic: "XNAS",
        instrument_key: "AAPL.XNAS",
        provider_config: null,
        created_at: "2026-01-01T00:00:00Z",
        updated_at: "2026-01-01T00:00:00Z",
      },
    ];

    const mockQuotes = [
      {
        id: "quote-1",
        asset_id: "asset-1",
        day: "2026-10-03",
        source: "mock",
        open: "220.00",
        high: "225.00",
        low: "219.50",
        close: "224.50",
        adjclose: "224.50",
        volume: "50000000",
        currency: "USD",
        notes: null,
        created_at: "2026-10-03T20:00:00Z",
        timestamp: "2026-10-03T20:00:00Z",
      },
    ];

    financialMock.listActiveAssets.mockResolvedValue(mockAssets);
    financialMock.listQuotesForAsset.mockResolvedValue(mockQuotes);

    render(
      <QueryClientProvider client={queryClient}>
        <BrowserRouter>
          <QuotesPage />
        </BrowserRouter>
      </QueryClientProvider>,
    );

    expect(await screen.findByText("AAPL")).toBeInTheDocument();

    // Verify Chart view button exists after quote loading resolves
    const chartTab = await screen.findByRole("button", {
      name: /Chart View|走势图表/i,
    });
    expect(chartTab).toBeInTheDocument();

    // Click Table view button
    const tableTab = screen.getByRole("button", {
      name: /Table View|明细表格/i,
    });
    fireEvent.click(tableTab);

    // In table view, table headers and cells appear
    expect(await screen.findByText(/High \/ Low|最高 \/ 最低/i)).toBeInTheDocument();
    expect(screen.getByText("50,000,000")).toBeInTheDocument();
  });

  it("renders timeframe buttons and allows toggling timeframe and indicators", async () => {
    const mockAssets = [
      {
        id: "asset-1",
        kind: "investment" as const,
        name: "Apple Inc.",
        display_code: "AAPL",
        notes: null,
        metadata: null,
        is_active: true,
        quote_mode: "manual" as const,
        quote_ccy: "USD",
        instrument_type: "equity" as const,
        instrument_symbol: "AAPL",
        instrument_exchange_mic: "XNAS",
        instrument_key: "AAPL.XNAS",
        provider_config: null,
        created_at: "2026-01-01T00:00:00Z",
        updated_at: "2026-01-01T00:00:00Z",
      },
    ];

    const mockQuotes = [
      {
        id: "quote-1",
        asset_id: "asset-1",
        day: "2026-10-03",
        source: "mock",
        open: "220.00",
        high: "225.00",
        low: "219.50",
        close: "224.50",
        adjclose: "224.50",
        volume: "50000000",
        currency: "USD",
        notes: null,
        created_at: "2026-10-03T20:00:00Z",
        timestamp: "2026-10-03T20:00:00Z",
      },
    ];

    financialMock.listActiveAssets.mockResolvedValue(mockAssets);
    financialMock.listQuotesForAsset.mockResolvedValue(mockQuotes);

    render(
      <QueryClientProvider client={queryClient}>
        <BrowserRouter>
          <QuotesPage />
        </BrowserRouter>
      </QueryClientProvider>,
    );

    expect(await screen.findByText("AAPL")).toBeInTheDocument();

    // Timeframe buttons exist
    const oneWeekBtn = await screen.findByRole("button", { name: /1W|1周/i });
    expect(oneWeekBtn).toBeInTheDocument();
    fireEvent.click(oneWeekBtn);

    // SMA indicator checkbox exists and can be toggled
    const smaCheckbox = screen.getByRole("checkbox");
    expect(smaCheckbox).toBeChecked();
    fireEvent.click(smaCheckbox);
    expect(smaCheckbox).not.toBeChecked();
  });
});
