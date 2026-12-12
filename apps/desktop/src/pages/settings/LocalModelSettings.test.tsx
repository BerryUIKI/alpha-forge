// LocalModelSettings tests.
//
// Two responsibilities, both asserted here: disclosure (say plainly whether
// text is scored on this machine) and installation (the one action that makes
// on-device scoring possible). The install states are the ones that decide
// whether a user can ever get a model, so each is covered: loading, success,
// failure, and already installed.

import { describe, expect, it, vi, beforeEach } from "vitest";
import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { LocalModelSettings } from "./LocalModelSettings";
import { desktopApi } from "@/lib/desktop-api";

const sentimentMock = vi.hoisted(() => ({
  getLocalModelStatus: vi.fn(),
  installLocalModel: vi.fn(),
}));

vi.mock("@/lib/desktop-api", () => ({
  desktopApi: { sentiment: sentimentMock },
}));

const status = (overrides: Partial<Awaited<ReturnType<typeof desktopApi.sentiment.getLocalModelStatus>>> = {}) => ({
  workerAvailable: true,
  installedLanguages: [] as string[],
  modelsDir: "/data/sentiment-models",
  missingLanguages: ["en", "zh"],
  installableLanguages: ["en"],
  ...overrides,
});

describe("LocalModelSettings", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    sentimentMock.installLocalModel.mockResolvedValue({
      language: "en",
      alreadyPresent: [],
      downloaded: ["en.onnx", "en.tokenizer.json"],
      bytesWritten: 83_000_000,
    });
  });

  it("reports on-device scoring as ready when a model and worker are present", async () => {
    sentimentMock.getLocalModelStatus.mockResolvedValue(
      status({
        installedLanguages: ["en"],
        missingLanguages: ["zh"],
        installableLanguages: [],
      }),
    );

    render(<LocalModelSettings />);

    expect(
      await screen.findByText(/本地打分已就绪|On-device scoring is ready/i),
    ).toBeInTheDocument();
    expect(screen.getByText("en")).toBeInTheDocument();
  });

  it("says cloud scoring is in use when no model is installed", async () => {
    sentimentMock.getLocalModelStatus.mockResolvedValue(status());

    render(<LocalModelSettings />);

    expect(
      await screen.findByText(/本地打分不可用|On-device scoring is unavailable/i),
    ).toBeInTheDocument();
    expect(
      screen.getByText(/尚未安装任何本地模型|No local model is installed/i),
    ).toBeInTheDocument();
  });

  it("flags a missing worker binary separately from a missing model", async () => {
    sentimentMock.getLocalModelStatus.mockResolvedValue(
      status({ workerAvailable: false }),
    );

    render(<LocalModelSettings />);

    expect(
      await screen.findByText(/未找到本地推理进程|local inference process was not found/i),
    ).toBeInTheDocument();
  });

  it("always discloses that scores are not advice", async () => {
    sentimentMock.getLocalModelStatus.mockResolvedValue(
      status({
        installedLanguages: ["en"],
        missingLanguages: [],
        installableLanguages: [],
      }),
    );

    render(<LocalModelSettings />);
    await screen.findByText(/本地打分已就绪|On-device scoring is ready/i);

    expect(
      screen.getByText(/不生成投资建议|produces no investment advice/i),
    ).toBeInTheDocument();
  });

  it("surfaces a load failure", async () => {
    sentimentMock.getLocalModelStatus.mockRejectedValue(new Error("backend down"));
    render(<LocalModelSettings />);
    expect(await screen.findByRole("alert")).toBeInTheDocument();
  });

  it("offers an install button only for a language the backend says is installable", async () => {
    // `zh` has no published ONNX graph. A button for it would promise a
    // download that can never succeed, so it must not be rendered.
    sentimentMock.getLocalModelStatus.mockResolvedValue(status());

    render(<LocalModelSettings />);

    expect(
      await screen.findByRole("button", { name: /下载 en 模型|Download en model/i }),
    ).toBeInTheDocument();
    expect(
      screen.queryByRole("button", { name: /下载 zh 模型|Download zh model/i }),
    ).not.toBeInTheDocument();
  });

  it("shows a pending state while the download is in flight", async () => {
    sentimentMock.getLocalModelStatus.mockResolvedValue(status());
    // Never resolves: this asserts the state the user sees *during* a download,
    // which is the only feedback an 83 MB fetch gets.
    sentimentMock.installLocalModel.mockReturnValue(new Promise(() => undefined));

    render(<LocalModelSettings />);
    fireEvent.click(
      await screen.findByRole("button", { name: /下载 en 模型|Download en model/i }),
    );

    expect(
      await screen.findByRole("button", { name: /正在下载 en 模型|Downloading en model/i }),
    ).toBeDisabled();
    expect(
      screen.getByText(/模型约 83 MB|about 83 MB/i),
    ).toBeInTheDocument();
  });

  it("reports success and refreshes the status after an install", async () => {
    sentimentMock.getLocalModelStatus.mockResolvedValue(status());

    render(<LocalModelSettings />);
    fireEvent.click(
      await screen.findByRole("button", { name: /下载 en 模型|Download en model/i }),
    );

    expect(
      await screen.findByText(/en 模型已安装并校验通过|The en model is installed and verified/i),
    ).toBeInTheDocument();
    expect(sentimentMock.installLocalModel).toHaveBeenCalledWith("en");
    // The language is no longer missing, so neither the button nor the missing
    // list may still show it.
    await waitFor(() =>
      expect(
        screen.queryByRole("button", { name: /下载 en 模型|Download en model/i }),
      ).not.toBeInTheDocument(),
    );
  });

  it("shows the backend's explanation when a language cannot be downloaded", async () => {
    // The distinction that matters: this failure is not transient, so the
    // message must say what to do instead of inviting a fruitless retry.
    sentimentMock.getLocalModelStatus.mockResolvedValue(status());
    sentimentMock.installLocalModel.mockRejectedValue({
      code: "VALIDATION",
      message: "The zh model publishes PyTorch weights only, so it has no ONNX graph to download.",
      recoverable: true,
    });

    render(<LocalModelSettings />);
    fireEvent.click(
      await screen.findByRole("button", { name: /下载 en 模型|Download en model/i }),
    );

    expect(await screen.findByRole("alert")).toHaveTextContent(/no ONNX graph to download/i);
  });

  it("falls back to its own copy when a failure carries no message", async () => {
    sentimentMock.getLocalModelStatus.mockResolvedValue(status());
    sentimentMock.installLocalModel.mockRejectedValue(undefined);

    render(<LocalModelSettings />);
    fireEvent.click(
      await screen.findByRole("button", { name: /下载 en 模型|Download en model/i }),
    );

    expect(await screen.findByRole("alert")).toHaveTextContent(
      /本地模型下载失败|local model could not be downloaded/i,
    );
  });

  it("does not offer a second install while one is running", async () => {
    sentimentMock.getLocalModelStatus.mockResolvedValue(
      status({ missingLanguages: ["en"], installableLanguages: ["en"] }),
    );
    let release: (value: unknown) => void = () => undefined;
    sentimentMock.installLocalModel.mockReturnValue(
      new Promise((resolve) => {
        release = resolve;
      }),
    );

    render(<LocalModelSettings />);
    const button = await screen.findByRole("button", {
      name: /下载 en 模型|Download en model/i,
    });
    fireEvent.click(button);
    await screen.findByRole("button", {
      name: /正在下载 en 模型|Downloading en model/i,
    });

    expect(sentimentMock.installLocalModel).toHaveBeenCalledTimes(1);

    release({
      language: "en",
      alreadyPresent: [],
      downloaded: ["en.onnx"],
      bytesWritten: 1,
    });
    await waitFor(() =>
      expect(
        screen.queryByRole("button", { name: /正在下载|Downloading/i }),
      ).not.toBeInTheDocument(),
    );
  });
});
