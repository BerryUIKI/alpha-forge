// NewsFeedSettings tests.
//
// The backend owns validation, so these assert the component's own contract:
// it renders what the backend stored, surfaces save failures, and never adds a
// feed the backend rejected.

import { describe, expect, it, vi, beforeEach } from "vitest";
import { render, screen, fireEvent, waitFor } from "@testing-library/react";
import { NewsFeedSettings } from "./NewsFeedSettings";
import { desktopApi } from "@/lib/desktop-api";

const sentimentMock = vi.hoisted(() => ({
  listNewsFeeds: vi.fn(),
  saveNewsFeeds: vi.fn(),
  getNewsProviderStatus: vi.fn(),
}));

vi.mock("@/lib/desktop-api", () => ({
  desktopApi: { sentiment: sentimentMock },
}));

describe("NewsFeedSettings", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    vi.mocked(desktopApi.sentiment.getNewsProviderStatus).mockResolvedValue("FIXTURE");
    vi.mocked(desktopApi.sentiment.listNewsFeeds).mockResolvedValue([]);
  });

  it("shows the empty state and the active source", async () => {
    render(<NewsFeedSettings />);
    expect(await screen.findByText(/No feeds configured|尚未配置订阅源/i)).toBeInTheDocument();
    expect(await screen.findByText("FIXTURE")).toBeInTheDocument();
  });

  it("renders configured feeds and adds a new one", async () => {
    vi.mocked(desktopApi.sentiment.listNewsFeeds).mockResolvedValue(["https://a.test/feed"]);
    vi.mocked(desktopApi.sentiment.saveNewsFeeds).mockResolvedValue([
      "https://a.test/feed",
      "https://b.test/rss",
    ]);

    render(<NewsFeedSettings />);
    expect(await screen.findByText("https://a.test/feed")).toBeInTheDocument();

    fireEvent.change(screen.getByLabelText(/https:\/\/example.com\/feed.xml/i), {
      target: { value: "https://b.test/rss" },
    });
    fireEvent.click(screen.getByRole("button", { name: /^Add$|^添加$/i }));

    await waitFor(() =>
      expect(desktopApi.sentiment.saveNewsFeeds).toHaveBeenCalledWith([
        "https://a.test/feed",
        "https://b.test/rss",
      ]),
    );
    expect(await screen.findByText("https://b.test/rss")).toBeInTheDocument();
  });

  it("surfaces a validation failure without dropping the existing feed", async () => {
    vi.mocked(desktopApi.sentiment.listNewsFeeds).mockResolvedValue(["https://a.test/feed"]);
    vi.mocked(desktopApi.sentiment.saveNewsFeeds).mockRejectedValue(new Error("validation"));

    render(<NewsFeedSettings />);
    await screen.findByText("https://a.test/feed");

    fireEvent.change(screen.getByLabelText(/https:\/\/example.com\/feed.xml/i), {
      target: { value: "http://insecure.test/feed" },
    });
    fireEvent.click(screen.getByRole("button", { name: /^Add$|^添加$/i }));

    expect(await screen.findByRole("alert")).toBeInTheDocument();
    // The rejected feed must not appear as if it were stored.
    expect(screen.queryByText("http://insecure.test/feed")).not.toBeInTheDocument();
    expect(screen.getByText("https://a.test/feed")).toBeInTheDocument();
  });

  it("removes a feed", async () => {
    vi.mocked(desktopApi.sentiment.listNewsFeeds).mockResolvedValue([
      "https://a.test/feed",
      "https://b.test/rss",
    ]);
    vi.mocked(desktopApi.sentiment.saveNewsFeeds).mockResolvedValue(["https://b.test/rss"]);

    render(<NewsFeedSettings />);
    await screen.findByText("https://a.test/feed");

    fireEvent.click(
      screen.getByRole("button", { name: /Remove: https:\/\/a.test\/feed|移除: https:\/\/a.test\/feed/i }),
    );

    await waitFor(() =>
      expect(desktopApi.sentiment.saveNewsFeeds).toHaveBeenCalledWith(["https://b.test/rss"]),
    );
    expect(screen.queryByText("https://a.test/feed")).not.toBeInTheDocument();
  });

  it("reports a load failure", async () => {
    vi.mocked(desktopApi.sentiment.listNewsFeeds).mockRejectedValue(new Error("backend down"));
    render(<NewsFeedSettings />);
    expect(await screen.findByRole("alert")).toBeInTheDocument();
  });
});
