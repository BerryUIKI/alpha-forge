#!/usr/bin/env node
// Stages the supervised worker binary where Tauri's `externalBin` expects it.
//
// Tauri looks for `binaries/<name>-<target-triple>[.exe]` and copies that file
// into the bundle. Cargo writes the binary to `target/<profile>/` without the
// triple suffix, so something has to bridge the two. Without this step the
// bundle step fails with "external binary not found", and — worse — a build
// that did succeed would ship a desktop app whose agent worker is missing at
// runtime.
//
// The profile follows what is being packaged: `release` for a real bundle,
// `debug` when Tauri is invoked with `--debug`.

import { execFileSync } from "node:child_process";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const isWindows = process.platform === "win32";
const exeName = isWindows ? "alphaforge-agent-worker.exe" : "alphaforge-agent-worker";

/** Maps a Node platform onto the Rust target triple Tauri uses for its suffix. */
function hostTriple() {
  const { platform, arch } = process;
  if (platform === "win32" && arch === "x64") return "x86_64-pc-windows-msvc";
  if (platform === "darwin" && arch === "arm64") return "aarch64-apple-darwin";
  if (platform === "darwin" && arch === "x64") return "x86_64-apple-darwin";
  if (platform === "linux" && arch === "x64") return "x86_64-unknown-linux-gnu";
  if (platform === "linux" && arch === "arm64") return "aarch64-unknown-linux-gnu";
  throw new Error(`Unsupported host for packaging: ${platform}/${arch}`);
}

function main() {
  const profile = process.argv.includes("--debug") ? "debug" : "release";
  const triple = hostTriple();

  const buildArgs = ["build", "-p", "agent-worker", "--bin", "alphaforge-agent-worker"];
  if (profile === "release") buildArgs.push("--release");

  console.log(`[stage-worker] Building worker (${profile})...`);
  execFileSync("cargo", buildArgs, { cwd: root, stdio: "inherit" });

  const built = path.join(root, "target", profile, exeName);
  if (!fs.existsSync(built)) {
    console.error(`[stage-worker] Expected ${built} to exist after the build.`);
    process.exit(1);
  }

  const destDir = path.join(root, "apps", "desktop", "src-tauri", "binaries");
  fs.mkdirSync(destDir, { recursive: true });
  const stem = isWindows ? "alphaforge-agent-worker" : "alphaforge-agent-worker";
  const dest = path.join(destDir, `${stem}-${triple}${isWindows ? ".exe" : ""}`);

  fs.copyFileSync(built, dest);
  const size = fs.statSync(dest).size;
  console.log(
    `[stage-worker] Staged ${path.relative(root, dest)} (${(size / 1024 / 1024).toFixed(1)} MB)`,
  );
}

main();
