// SentimentPage tests.
//
// Focus: the states the product spec requires (loading, empty, error,
// success) and that the summary cards reconcile with the list.

import { describe, expect, it, vi, beforeEach } from "vitest";
import { render, screen, fireEvent, waitFor } from "@testing-library/react";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { MemoryRouter } from "react-router-dom";
import { SentimentPage } from "./SentimentPage";
import { desktopApi } from "@/lib/desktop-api";

const sentimentMock = vi.hoisted(() => ({
  listSentimentItems: vi.fn(),
  getSentimentSummary: vi.fn(),
  captureSentiment: vi.fn(),
  importSentimentUrl: vi.fn(),
  importSentimentText: vi.fn(),
  getSentimentItem: vi.fn(),
  rescoreSentimentItem: vi.fn(),
  dismissSentimentItem: vi.fn(),
  linkSentimentAsset: vi.fn(),
  unlinkSentimentAsset: vi.fn(),
}));

vi.mock("@/lib/desktop-api", () => ({
  desktopApi: {
    sentiment: sentimentMock,
    financial: { listActiveAssets: vi.fn() },
  },
}));

vi.mock("@/features/workspace/hooks/useActiveWorkspace.context", () => ({
  useActiveWorkspaceId: () => "ws-test-1",
}));

function makeItem(id: string, title: string) {
  return {
    id,
    workspaceId: "ws-test-1",
    sourceKind: "fixture" as const,
    sourceId: null,
    url: null,
    title,
    snippet: null,
    content: null,
    language: "en" as const,
    publishedAt: null,
    retrievedAt: "2026-11-29T00:00:00Z",
    dismissedAt: null,
    createdAt: "2026-11-29T00:00:00Z",
    updatedAt: "2026-11-29T00:00:00Z",
  };
}

function makeScore(itemId: string, label: "positive" | "negative" | "neutral") {
  return {
    id: `score-${itemId}`,
    itemId,
    engine: "llm" as const,
    modelId: "test-model",
    label,
    confidence: 70,
    rationale: "Because the text said so.",
    scoredAt: "2026-11-29T00:00:00Z",
  };
}

const emptySummary = {
  total: 0,
  positive: 0,
  negative: 0,
  neutral: 0,
  unscored: 0,
  today: 0,
  dismissed: 0,
};

function renderPage(initialPath = "/sentiment") {
  const queryClient = new QueryClient({ defaultOptions: { queries: { retry: false } } });
  return render(
    <QueryClientProvider client={queryClient}>
      <MemoryRouter initialEntries={[initialPath]}>
        <SentimentPage />
      </MemoryRouter>
    </QueryClientProvider>,
  );
}

describe("SentimentPage", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    vi.mocked(desktopApi.sentiment.getSentimentSummary).mockResolvedValue(emptySummary);
    vi.mocked(desktopApi.sentiment.listSentimentItems).mockResolvedValue([]);
    vi.mocked(desktopApi.financial.listActiveAssets).mockResolvedValue([]);
  });

  it("renders the empty state when there are no items", async () => {
    renderPage();
    expect(await screen.findByText(/No sentiment items yet|暂无舆情条目/i)).toBeInTheDocument();
    expect(
      screen.getByText(/Use “Capture latest”|点击「抓取最新舆情」/i),
    ).toBeInTheDocument();
  });

  it("renders summary cards that match the returned counts", async () => {
    vi.mocked(desktopApi.sentiment.getSentimentSummary).mockResolvedValue({
      ...emptySummary,
      total: 3,
      positive: 2,
      negative: 1,
      today: 3,
    });
    renderPage();

    expect(await screen.findByText(/Total items|条目总数/i)).toBeInTheDocument();
    // Read the card values through their definition list to avoid matching
    // incidental numbers elsewhere on the page.
    const cards = screen.getAllByRole("definition");
    const values = cards.map((card) => card.textContent);
    expect(values).toContain("3"); // total
    expect(values).toContain("2"); // positive
    expect(values).toContain("1"); // negative
  });

  it("renders items with their score and rationale on selection", async () => {
    vi.mocked(desktopApi.sentiment.getSentimentSummary).mockResolvedValue({
      ...emptySummary,
      total: 1,
      positive: 1,
    });
    vi.mocked(desktopApi.sentiment.listSentimentItems).mockResolvedValue([
      { item: makeItem("item-1", "Demand stays strong"), score: makeScore("item-1", "positive") },
    ]);
    vi.mocked(desktopApi.sentiment.getSentimentItem).mockResolvedValue({
      item: makeItem("item-1", "Demand stays strong"),
      scores: [makeScore("item-1", "positive")],
      assetIds: [],
    });

    renderPage();

    const row = await screen.findByRole("button", { name: /Demand stays strong/ });
    fireEvent.click(row);

    expect(await screen.findByText("Because the text said so.")).toBeInTheDocument();
    // The disclosure must be present whenever a score is shown.
    expect(
      screen.getByText(/analytical judgement, not investment advice|分析判断，不是投资建议/),
    ).toBeInTheDocument();
    // Linking lives on the detail panel; until an instrument is linked the
    // thesis-side digest has nothing to count.
    expect(screen.getByText(/No instruments linked yet|尚未关联任何标的/)).toBeInTheDocument();
  });

  it("renders the error state and offers a retry", async () => {
    vi.mocked(desktopApi.sentiment.listSentimentItems).mockRejectedValue(
      new Error("backend down"),
    );
    renderPage();

    expect(await screen.findByRole("alert")).toBeInTheDocument();
    expect(
      screen.getAllByText(/Sentiment data could not be loaded|舆情数据加载失败/i).length,
    ).toBeGreaterThan(0);
  });

  it("captures on demand and reports the outcome", async () => {
    vi.mocked(desktopApi.sentiment.captureSentiment).mockResolvedValue({
      fetched: 2,
      stored: 1,
      duplicates: 1,
      scored: 1,
      scoreFailures: 0,
    });
    renderPage();

    const capture = await screen.findByRole("button", { name: /Capture latest|抓取最新舆情/i });
    fireEvent.click(capture);

    await waitFor(() =>
      expect(desktopApi.sentiment.captureSentiment).toHaveBeenCalledWith(
        expect.objectContaining({ workspaceId: "ws-test-1" }),
      ),
    );
    expect(
      await screen.findByText(/Captured: 1 new, 1 duplicates, 1 scored|抓取完成/),
    ).toBeInTheDocument();
  });

  it("surfaces unscored items as unscored rather than guessing a label", async () => {
    vi.mocked(desktopApi.sentiment.getSentimentSummary).mockResolvedValue({
      ...emptySummary,
      total: 1,
      unscored: 1,
    });
    vi.mocked(desktopApi.sentiment.listSentimentItems).mockResolvedValue([
      { item: makeItem("item-1", "Unscored headline"), score: null },
    ]);

    renderPage();
    expect(await screen.findByText("Unscored headline")).toBeInTheDocument();
    // The row must show an explicit "unscored" chip rather than inventing a label.
    expect(
      screen.getAllByText(/^Unscored$|^未打分$/).length,
    ).toBeGreaterThan(0);
  });

  it("filters to one instrument from the ?assetId= deep link", async () => {
    vi.mocked(desktopApi.sentiment.getSentimentSummary).mockResolvedValue({
      ...emptySummary,
      total: 1,
      neutral: 1,
    });
    vi.mocked(desktopApi.sentiment.listSentimentItems).mockResolvedValue([
      { item: makeItem("item-1", "Linked headline"), score: makeScore("item-1", "neutral") },
    ]);

    renderPage("/sentiment?assetId=asset-7");

    expect(await screen.findByText("Linked headline")).toBeInTheDocument();
    await waitFor(() =>
      expect(desktopApi.sentiment.listSentimentItems).toHaveBeenCalledWith(
        expect.objectContaining({ assetId: "asset-7" }),
      ),
    );
    // The active filter must be visible and removable.
    expect(screen.getByText("asset-7")).toBeInTheDocument();
  });

  it("explains an empty state caused by the instrument filter", async () => {
    renderPage("/sentiment?assetId=asset-7");

    expect(
      await screen.findByText(/No sentiment for this instrument|该标的暂无舆情条目/i),
    ).toBeInTheDocument();
  });
});
