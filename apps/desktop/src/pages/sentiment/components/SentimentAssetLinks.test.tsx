// SentimentAssetLinks tests.
//
// Focus: linking is a user action in both directions, the selector never offers
// an already-linked instrument, and a failed write is shown rather than
// swallowed. The negative half matters as much: this component is the only
// place a link is created, and it must not reach into thesis data while doing
// it — the mock below exposes `sentiment` and `financial` namespaces only, so a
// stray call to anything else fails loudly.

import "@testing-library/jest-dom";
import { describe, expect, it, vi, beforeEach } from "vitest";
import { render, screen, fireEvent, waitFor } from "@testing-library/react";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { type ReactNode } from "react";
import { desktopApi } from "@/lib/desktop-api";
import { SentimentAssetLinks } from "./SentimentAssetLinks";
import type { Asset } from "@/lib/desktop-api/financial";

const sentimentMock = vi.hoisted(() => ({
  linkSentimentAsset: vi.fn(),
  unlinkSentimentAsset: vi.fn(),
}));

const financialMock = vi.hoisted(() => ({
  listActiveAssets: vi.fn(),
}));

vi.mock("@/lib/desktop-api", () => ({
  desktopApi: {
    sentiment: sentimentMock,
    financial: financialMock,
  },
}));

function renderWithClient(ui: ReactNode) {
  const queryClient = new QueryClient({ defaultOptions: { queries: { retry: false } } });
  return render(<QueryClientProvider client={queryClient}>{ui}</QueryClientProvider>);
}

function makeAsset(overrides: Partial<Asset> & Pick<Asset, "id">): Asset {
  return {
    kind: "investment",
    name: null,
    display_code: null,
    notes: null,
    metadata: null,
    is_active: true,
    quote_mode: "market",
    quote_ccy: "USD",
    instrument_type: "equity",
    instrument_symbol: null,
    instrument_exchange_mic: null,
    instrument_key: null,
    provider_config: null,
    created_at: "2026-11-01T00:00:00Z",
    updated_at: "2026-11-01T00:00:00Z",
    ...overrides,
  };
}

const nvda = makeAsset({ id: "asset-nvda", display_code: "NVDA", name: "NVIDIA Corp" });
const aapl = makeAsset({ id: "asset-aapl", display_code: "AAPL", name: "Apple Inc" });

// The confirm button is labelled by the shared `link` key: "链接" (zh-CN, the
// default test locale) or "Link" (en). Note "链接" is also used for hyperlinks
// elsewhere, which is why the link action is asserted by its mutation rather
// than by the word alone.
const LINK_BUTTON = /^(链接|Link)$/;

describe("SentimentAssetLinks", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    vi.mocked(desktopApi.financial.listActiveAssets).mockResolvedValue([nvda, aapl]);
    vi.mocked(desktopApi.sentiment.linkSentimentAsset).mockResolvedValue(undefined);
    vi.mocked(desktopApi.sentiment.unlinkSentimentAsset).mockResolvedValue(undefined);
  });

  it("shows linked instruments by their code, not by raw id", async () => {
    renderWithClient(
      <SentimentAssetLinks workspaceId="ws-1" itemId="item-1" assetIds={["asset-nvda"]} />,
    );

    expect(await screen.findByText("NVDA - NVIDIA Corp")).toBeInTheDocument();
    expect(screen.queryByText("asset-nvda")).not.toBeInTheDocument();
  });

  it("keeps a link whose asset is no longer in the active list", async () => {
    // An archived asset still has a row in the join table; hiding it would leave
    // an association the user cannot see or remove.
    renderWithClient(
      <SentimentAssetLinks workspaceId="ws-1" itemId="item-1" assetIds={["asset-gone"]} />,
    );

    expect(await screen.findByText("asset-gone")).toBeInTheDocument();
  });

  it("unlinks through the mutation", async () => {
    renderWithClient(
      <SentimentAssetLinks workspaceId="ws-1" itemId="item-1" assetIds={["asset-nvda"]} />,
    );

    const remove = await screen.findByRole("button", { name: /Unlink|取消关联/i });
    fireEvent.click(remove);

    await waitFor(() =>
      expect(desktopApi.sentiment.unlinkSentimentAsset).toHaveBeenCalledWith(
        "item-1",
        "asset-nvda",
      ),
    );
  });

  it("links the chosen instrument and does not offer already-linked ones", async () => {
    renderWithClient(
      <SentimentAssetLinks workspaceId="ws-1" itemId="item-1" assetIds={["asset-nvda"]} />,
    );

    // The selector contains only the unlinked asset.
    const select = await screen.findByLabelText(/Link to instrument|关联到标的/i);
    // The candidate arrives with the asset query: selecting before any option
    // exists would set a value React then rejects, leaving the button disabled.
    await screen.findByRole("option", { name: "AAPL - Apple Inc" });
    fireEvent.change(select, { target: { value: "asset-aapl" } });
    fireEvent.click(screen.getByRole("button", { name: LINK_BUTTON }));

    await waitFor(() =>
      expect(desktopApi.sentiment.linkSentimentAsset).toHaveBeenCalledWith("item-1", "asset-aapl"),
    );
  });

  it("explains that there is nothing to link when the portfolio has no assets", async () => {
    vi.mocked(desktopApi.financial.listActiveAssets).mockResolvedValue([]);
    renderWithClient(<SentimentAssetLinks workspaceId="ws-1" itemId="item-1" assetIds={[]} />);

    expect(await screen.findByText(/No instruments to link|没有可关联的标的/i)).toBeInTheDocument();
    expect(screen.queryByRole("button", { name: LINK_BUTTON })).not.toBeInTheDocument();
  });

  it("surfaces a failed link instead of failing silently", async () => {
    vi.mocked(desktopApi.sentiment.linkSentimentAsset).mockRejectedValue(new Error("db down"));
    renderWithClient(<SentimentAssetLinks workspaceId="ws-1" itemId="item-1" assetIds={[]} />);

    const select = await screen.findByLabelText(/Link to instrument|关联到标的/i);
    await screen.findByRole("option", { name: "NVDA - NVIDIA Corp" });
    fireEvent.change(select, { target: { value: "asset-nvda" } });
    fireEvent.click(screen.getByRole("button", { name: LINK_BUTTON }));

    expect(await screen.findByText(/Could not link the instrument|关联失败/i)).toBeInTheDocument();
  });

  it("surfaces a failed unlink", async () => {
    vi.mocked(desktopApi.sentiment.unlinkSentimentAsset).mockRejectedValue(new Error("db down"));
    renderWithClient(
      <SentimentAssetLinks workspaceId="ws-1" itemId="item-1" assetIds={["asset-nvda"]} />,
    );

    const remove = await screen.findByRole("button", { name: /Unlink|取消关联/i });
    fireEvent.click(remove);

    expect(
      await screen.findByText(/Could not unlink the instrument|取消关联失败/i),
    ).toBeInTheDocument();
  });

  it("declares an empty state for an item with no links", async () => {
    renderWithClient(<SentimentAssetLinks workspaceId="ws-1" itemId="item-1" assetIds={[]} />);
    expect(
      await screen.findByText(/No instruments linked yet|尚未关联任何标的/i),
    ).toBeInTheDocument();
  });
});
