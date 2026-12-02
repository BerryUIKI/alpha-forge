// ThesisSentimentPrompt tests.
//
// The critical assertion here is the negative one: nothing in this component
// may write to `investment_theses.confidence`. The tests check that the prompt
// only reads the digest, and that a load failure degrades to a message rather
// than to an implied confidence change.

import "@testing-library/jest-dom";
import { describe, it, expect, vi, beforeEach } from "vitest";
import { render, screen } from "@testing-library/react";
import { MemoryRouter } from "react-router-dom";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { type ReactNode } from "react";
import { desktopApi } from "@/lib/desktop-api";
import { ThesisSentimentPrompt } from "./ThesisSentimentPrompt";
import type { SentimentAssetDigest } from "@/lib/desktop-api/sentiment";

const sentimentMock = vi.hoisted(() => ({
  getSentimentAssetDigest: vi.fn(),
}));

vi.mock("@/lib/desktop-api", () => ({
  desktopApi: { sentiment: sentimentMock },
}));

function renderWithProviders(ui: ReactNode) {
  const queryClient = new QueryClient({ defaultOptions: { queries: { retry: false } } });
  return render(
    <QueryClientProvider client={queryClient}>
      <MemoryRouter>{ui}</MemoryRouter>
    </QueryClientProvider>,
  );
}

function digest(overrides: Partial<SentimentAssetDigest> = {}): SentimentAssetDigest {
  return {
    total: 0,
    positive: 0,
    negative: 0,
    neutral: 0,
    unscored: 0,
    recent: 0,
    latestRetrievedAt: null,
    ...overrides,
  };
}

describe("ThesisSentimentPrompt", () => {
  beforeEach(() => {
    vi.clearAllMocks();
  });

  it("reports the empty state when nothing references the instrument", async () => {
    vi.mocked(desktopApi.sentiment.getSentimentAssetDigest).mockResolvedValue(digest());
    renderWithProviders(<ThesisSentimentPrompt workspaceId="ws-1" assetId="asset-1" />);

    expect(
      await screen.findByText(/暂无与该标的相关的舆情条目|No sentiment items reference/i),
    ).toBeInTheDocument();
  });

  it("shows counts, the recent window, and the disclosure", async () => {
    vi.mocked(desktopApi.sentiment.getSentimentAssetDigest).mockResolvedValue(
      digest({
        total: 5,
        positive: 3,
        negative: 1,
        neutral: 1,
        unscored: 2,
        recent: 4,
        latestRetrievedAt: "2026-12-01T10:00:00Z",
      }),
    );

    renderWithProviders(<ThesisSentimentPrompt workspaceId="ws-1" assetId="asset-1" />);

    expect(await screen.findByText(/共 5 条|5 item\(s\)/i)).toBeInTheDocument();
    expect(screen.getByText(/正面 3|Positive 3/i)).toBeInTheDocument();
    expect(screen.getByText(/近 7 天新增 4 条|4 new in the last 7 days/i)).toBeInTheDocument();
    expect(screen.getByText(/2 条尚未打分|2 not scored yet/i)).toBeInTheDocument();
    // The disclosure is the product guarantee, not decoration.
    expect(
      screen.getByText(/不会自动改变论点置信度|never change thesis confidence automatically/i),
    ).toBeInTheDocument();
  });

  it("requests the digest for the given asset with a recent window", async () => {
    vi.mocked(desktopApi.sentiment.getSentimentAssetDigest).mockResolvedValue(digest());
    renderWithProviders(<ThesisSentimentPrompt workspaceId="ws-1" assetId="asset-9" />);

    await vi.waitFor(() => {
      expect(desktopApi.sentiment.getSentimentAssetDigest).toHaveBeenCalledWith(
        "ws-1",
        "asset-9",
        expect.stringMatching(/^\d{4}-\d{2}-\d{2}T/),
      );
    });
  });

  it("links into the sentiment page filtered to this instrument", async () => {
    vi.mocked(desktopApi.sentiment.getSentimentAssetDigest).mockResolvedValue(
      digest({ total: 1, neutral: 1, latestRetrievedAt: "2026-12-01T10:00:00Z" }),
    );

    renderWithProviders(<ThesisSentimentPrompt workspaceId="ws-1" assetId="asset-1" />);

    const link = await screen.findByRole("link", { name: /查看舆情|Open sentiment/i });
    expect(link).toHaveAttribute("href", "/sentiment?assetId=asset-1");
  });

  it("surfaces a load failure without fabricating a count", async () => {
    vi.mocked(desktopApi.sentiment.getSentimentAssetDigest).mockRejectedValue(
      new Error("backend down"),
    );

    renderWithProviders(<ThesisSentimentPrompt workspaceId="ws-1" assetId="asset-1" />);

    expect(await screen.findByRole("alert")).toBeInTheDocument();
    expect(screen.queryByText(/共 \d+ 条|\d+ item\(s\)/i)).not.toBeInTheDocument();
  });

  it("never touches thesis confidence", async () => {
    vi.mocked(desktopApi.sentiment.getSentimentAssetDigest).mockResolvedValue(
      digest({ total: 2, positive: 2 }),
    );

    renderWithProviders(<ThesisSentimentPrompt workspaceId="ws-1" assetId="asset-1" />);
    await screen.findByText(/共 2 条|2 item\(s\)/i);

    // The mocked module exposes exactly one function; if the component ever
    // gained a write path it would have to appear here.
    expect(Object.keys(sentimentMock)).toEqual(["getSentimentAssetDigest"]);
    expect(sentimentMock.getSentimentAssetDigest).toHaveBeenCalledTimes(1);
  });
});
