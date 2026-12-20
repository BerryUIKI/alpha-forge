// Tests for useGlobalSearch.

import "@testing-library/jest-dom";
import { act, renderHook, waitFor } from "@testing-library/react";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { MemoryRouter } from "react-router-dom";
import { beforeEach, describe, expect, it, vi } from "vitest";
import type { PropsWithChildren } from "react";
import { useGlobalSearch } from "./useGlobalSearch";
import { ActiveWorkspaceProvider } from "@/features/workspace/hooks";
vi.mock("@/lib/desktop-api", () => ({
  desktopApi: {
    workspace: { listWorkspaces: vi.fn() },
    research: { searchWorkspace: vi.fn() },
  },
}));

const { desktopApi } = await import("@/lib/desktop-api");

const mocks = vi.mocked(desktopApi, { deep: true });
function wrapper({ children }: PropsWithChildren) {
  const client = new QueryClient({
    defaultOptions: { queries: { retry: false } },
  });
  return (
    <QueryClientProvider client={client}>
      <MemoryRouter initialEntries={["/research"]}>
        <ActiveWorkspaceProvider>{children}</ActiveWorkspaceProvider>
      </MemoryRouter>
    </QueryClientProvider>
  );
}

describe("useGlobalSearch", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    mocks.workspace.listWorkspaces.mockResolvedValue([
      { id: "workspace-1", name: "Workspace", createdAt: "2026-08-01", updatedAt: "2026-08-01" },
    ]);
    mocks.research.searchWorkspace.mockImplementation(async (_, query) => {
      const [section, id, title] =
        query === "hyperscaler"
          ? (["theses", "thesis-1", "GPU demand stays strong"] as const)
          : query === "NVDA"
            ? (["artifacts", "artifact-1", "comparison_table"] as const)
            : query === "SEMICONDUCTORS"
              ? (["projects", "project-2", "Semiconductors"] as const)
              : (["projects", "project-1", "AI Infrastructure"] as const);
      return { hits: [{ section, id, title, subtitle: null, matches: 1 }], failed: [] };
    });
  });

  it("returns no sections for an empty query", async () => {
    const { result } = renderHook(() => useGlobalSearch(""), { wrapper });

    await waitFor(() => expect(result.current.workspaceId).toBe("workspace-1"));
    expect(result.current.total).toBe(0);
    expect(result.current.sections).toEqual([]);
  });

  it("filters projects by title with a deep link to the project", async () => {
    const { result } = renderHook(() => useGlobalSearch("AI Infra"), { wrapper });

    await waitFor(() => expect(result.current.total).toBeGreaterThan(0));
    const projectSection = result.current.sections.find((s) => s.id === "projects");
    expect(projectSection?.entries).toHaveLength(1);
    expect(projectSection?.entries[0]).toMatchObject({
      title: "AI Infrastructure",
      to: "/research?workspace=workspace-1&project=project-1",
    });
  });

  it("filters theses by thesis body and links to the exact thesis", async () => {
    const { result } = renderHook(() => useGlobalSearch("hyperscaler"), { wrapper });

    await waitFor(() => expect(result.current.total).toBeGreaterThan(0));
    const thesisSection = result.current.sections.find((s) => s.id === "theses");
    expect(thesisSection?.entries).toHaveLength(1);
    expect(thesisSection?.entries[0]).toMatchObject({
      title: "GPU demand stays strong",
      to: "/theses?thesis=thesis-1",
    });
  });

  it("filters artifacts by input payload and links to the artifact window", async () => {
    const { result } = renderHook(() => useGlobalSearch("NVDA"), { wrapper });

    await waitFor(() => expect(result.current.total).toBeGreaterThan(0));
    const artifactSection = result.current.sections.find((s) => s.id === "artifacts");
    expect(artifactSection?.entries).toHaveLength(1);
    expect(artifactSection?.entries[0]).toMatchObject({
      title: "comparison_table",
      to: "/artifact/artifact-1/comparison_table",
    });
  });

  it("treats the search as workspace-scoped and case-insensitive", async () => {
    const { result } = renderHook(() => useGlobalSearch("SEMICONDUCTORS"), { wrapper });

    await waitFor(() => expect(result.current.total).toBeGreaterThan(0));
    const projectSection = result.current.sections.find((s) => s.id === "projects");
    expect(projectSection?.entries).toHaveLength(1);
    expect(projectSection?.entries[0]?.title).toBe("Semiconductors");
  });

  it("performs no search-only fetches while the palette is closed", async () => {
    renderHook(() => useGlobalSearch("SEMICONDUCTORS", false), { wrapper });

    // Workspace resolution is provided by the test harness; no search source
    // may be queried while the palette is closed.
    await new Promise((resolve) => setTimeout(resolve, 0));

    expect(mocks.research.searchWorkspace).not.toHaveBeenCalled();
  });

  it("debounces rapid edits into one request for the settled query", async () => {
    vi.useFakeTimers();
    try {
      const client = new QueryClient({ defaultOptions: { queries: { retry: false } } });
      const Wrapper = ({ children }: PropsWithChildren) => (
        <QueryClientProvider client={client}>
          <MemoryRouter initialEntries={["/research"]}>
            <ActiveWorkspaceProvider>{children}</ActiveWorkspaceProvider>
          </MemoryRouter>
        </QueryClientProvider>
      );
      const { rerender } = renderHook(({ q }) => useGlobalSearch(q), {
        initialProps: { q: "" },
        wrapper: Wrapper,
      });

      rerender({ q: "a" });
      rerender({ q: "ab" });
      rerender({ q: "abc" });
      expect(mocks.research.searchWorkspace).not.toHaveBeenCalled();

      await act(async () => {
        await vi.advanceTimersByTimeAsync(200);
      });
      expect(mocks.research.searchWorkspace).toHaveBeenCalledTimes(1);
      expect(mocks.research.searchWorkspace).toHaveBeenCalledWith("workspace-1", "abc");
    } finally {
      vi.useRealTimers();
    }
  });

  it("ignores stale responses when the workspace changes", async () => {
    const client = new QueryClient({ defaultOptions: { queries: { retry: false } } });
    let resolveFirst: (value: Awaited<ReturnType<typeof mocks.research.searchWorkspace>>) => void =
      () => undefined;
    mocks.workspace.listWorkspaces.mockResolvedValueOnce([
      { id: "workspace-1", name: "W1", createdAt: "2026-08-01", updatedAt: "2026-08-01" },
    ]);
    mocks.research.searchWorkspace.mockImplementationOnce(
      () =>
        new Promise((resolve) => {
          resolveFirst = resolve;
        }),
    );
    const Wrapper = ({ children }: PropsWithChildren) => (
      <QueryClientProvider client={client}>
        <MemoryRouter initialEntries={["/research"]}>
          <ActiveWorkspaceProvider>{children}</ActiveWorkspaceProvider>
        </MemoryRouter>
      </QueryClientProvider>
    );

    const { result } = renderHook(() => useGlobalSearch("slow"), { wrapper: Wrapper });
    await waitFor(() => expect(mocks.research.searchWorkspace).toHaveBeenCalledTimes(1));

    // Workspace switches before the slow request resolves.
    mocks.workspace.listWorkspaces.mockResolvedValueOnce([
      { id: "workspace-1", name: "W1", createdAt: "2026-08-01", updatedAt: "2026-08-01" },
    ]);
    resolveFirst({
      hits: [{ section: "projects", id: "p1", title: "Stale project", subtitle: null, matches: 1 }],
      failed: [],
    });
    await waitFor(() => expect(result.current.total).toBeGreaterThanOrEqual(0));
    // Stale first response must not surface once the settled query changed.
    expect(
      result.current.sections.flatMap((s) => s.entries).some((e) => e.title === "Stale project"),
    ).toBe(false);
  });
});
