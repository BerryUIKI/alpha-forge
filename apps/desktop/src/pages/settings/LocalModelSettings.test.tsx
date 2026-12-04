// LocalModelSettings tests.
//
// The component's job is disclosure: say plainly whether text is scored on this
// machine. These assert the three realistic states (ready, unavailable, no
// worker) and that a backend failure is surfaced rather than papered over.

import { describe, expect, it, vi, beforeEach } from "vitest";
import { render, screen } from "@testing-library/react";
import { LocalModelSettings } from "./LocalModelSettings";
import { desktopApi } from "@/lib/desktop-api";

const sentimentMock = vi.hoisted(() => ({
  getLocalModelStatus: vi.fn(),
}));

vi.mock("@/lib/desktop-api", () => ({
  desktopApi: { sentiment: sentimentMock },
}));

describe("LocalModelSettings", () => {
  beforeEach(() => {
    vi.clearAllMocks();
  });

  it("reports on-device scoring as ready when a model and worker are present", async () => {
    vi.mocked(desktopApi.sentiment.getLocalModelStatus).mockResolvedValue({
      workerAvailable: true,
      installedLanguages: ["en"],
      modelsDir: "/data/sentiment-models",
      missingLanguages: ["zh"],
    });

    render(<LocalModelSettings />);

    expect(
      await screen.findByText(/本地打分已就绪|On-device scoring is ready/i),
    ).toBeInTheDocument();
    expect(screen.getByText("en")).toBeInTheDocument();
  });

  it("says cloud scoring is in use when no model is installed", async () => {
    vi.mocked(desktopApi.sentiment.getLocalModelStatus).mockResolvedValue({
      workerAvailable: true,
      installedLanguages: [],
      modelsDir: "/data/sentiment-models",
      missingLanguages: ["en", "zh"],
    });

    render(<LocalModelSettings />);

    expect(
      await screen.findByText(/本地打分不可用|On-device scoring is unavailable/i),
    ).toBeInTheDocument();
    expect(
      screen.getByText(/尚未安装任何本地模型|No local model is installed/i),
    ).toBeInTheDocument();
  });

  it("flags a missing worker binary separately from a missing model", async () => {
    vi.mocked(desktopApi.sentiment.getLocalModelStatus).mockResolvedValue({
      workerAvailable: false,
      installedLanguages: [],
      modelsDir: "/data/sentiment-models",
      missingLanguages: ["en", "zh"],
    });

    render(<LocalModelSettings />);

    expect(
      await screen.findByText(/未找到本地推理进程|local inference process was not found/i),
    ).toBeInTheDocument();
  });

  it("always discloses that scores are not advice", async () => {
    vi.mocked(desktopApi.sentiment.getLocalModelStatus).mockResolvedValue({
      workerAvailable: true,
      installedLanguages: ["en"],
      modelsDir: "/m",
      missingLanguages: [],
    });

    render(<LocalModelSettings />);
    await screen.findByText(/本地打分已就绪|On-device scoring is ready/i);

    expect(
      screen.getByText(/不生成投资建议|produces no investment advice/i),
    ).toBeInTheDocument();
  });

  it("surfaces a load failure", async () => {
    vi.mocked(desktopApi.sentiment.getLocalModelStatus).mockRejectedValue(
      new Error("backend down"),
    );
    render(<LocalModelSettings />);
    expect(await screen.findByRole("alert")).toBeInTheDocument();
  });
});
