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
  const placeholder = process.argv.includes("--placeholder");
  const profile = process.argv.includes("--debug") ? "debug" : "release";
  const triple = hostTriple();

  const destDir = path.join(root, "apps", "desktop", "src-tauri", "binaries");
  const dest = path.join(destDir, `alphaforge-agent-worker-${triple}${isWindows ? ".exe" : ""}`);

  // `--placeholder` satisfies Tauri's build script for jobs that only compile
  // the workspace (clippy, tests) and never produce a bundle. Tauri requires
  // the externalBin file to exist at *build* time, not only at bundle time, so
  // a compile-only CI job fails without it. The file is never shipped: the
  // release pipeline runs the real staging step, and the smoke check asserts
  // that the real script and script entry still exist.
  if (placeholder) {
    fs.mkdirSync(destDir, { recursive: true });
    if (!fs.existsSync(dest)) {
      fs.writeFileSync(dest, "");
      console.log(`[stage-worker] Wrote compile-only placeholder ${path.relative(root, dest)}`);
    } else {
      console.log(`[stage-worker] Placeholder already satisfied by ${path.relative(root, dest)}`);
    }
    return;
  }

  const buildArgs = ["build", "-p", "agent-worker", "--bin", "alphaforge-agent-worker"];
  if (profile === "release") buildArgs.push("--release");

  console.log(`[stage-worker] Building worker (${profile})...`);
  execFileSync("cargo", buildArgs, { cwd: root, stdio: "inherit" });

  const built = path.join(root, "target", profile, exeName);
  if (!fs.existsSync(built)) {
    console.error(`[stage-worker] Expected ${built} to exist after the build.`);
    process.exit(1);
  }

  fs.mkdirSync(destDir, { recursive: true });
  fs.copyFileSync(built, dest);
  const size = fs.statSync(dest).size;
  if (size === 0) {
    console.error("[stage-worker] Refusing to stage a zero-byte worker binary.");
    process.exit(1);
  }
  console.log(
    `[stage-worker] Staged ${path.relative(root, dest)} (${(size / 1024 / 1024).toFixed(1)} MB)`,
  );
}

main();
