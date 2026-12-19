import { it, expect, vi } from "vitest";
import { renderHook, waitFor } from "@testing-library/react";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import type { PropsWithChildren } from "react";
import { useDashboardActivity, useDashboardSummary } from "./useDashboardData";

const api = vi.hoisted(() => ({
  agent: { listAgentTasks: vi.fn() },
  research: { listResearchProjects: vi.fn() },
  thesis: { listTheses: vi.fn() },
  financial: { getPortfolioOverview: vi.fn() },
}));
vi.mock("@/lib/desktop-api", () => ({ desktopApi: api }));

it("retains full chronological history and healthy sources on a partial failure", async () => {
  const client = new QueryClient({
    defaultOptions: { queries: { retry: false, staleTime: 30000 } },
  });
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
    {
      wrapper: ({ children }: PropsWithChildren) => (
        <QueryClientProvider client={client}>{children}</QueryClientProvider>
      ),
    },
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
