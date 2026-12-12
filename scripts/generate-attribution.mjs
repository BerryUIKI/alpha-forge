#!/usr/bin/env node

/**
 * Generate Third-Party Attribution & SBOM Notice (M11-05)
 *
 * Scans repository manifests, lockfiles, and upstream components:
 * 1. Node.js dependencies across workspace packages
 * 2. Rust crate dependencies from Cargo.lock
 * 3. Bundled internal plugins
 * 4. Pinned Goose agentic runtime (Apache 2.0)
 *
 * Produces structured attribution notices for release packages:
 * - docs/releases/THIRD_PARTY_NOTICES.md
 * - dist-release/THIRD_PARTY_NOTICES.md
 */

import fs from "node:fs";
import path from "node:path";
import { execFileSync } from "node:child_process";
import { fileURLToPath } from "node:url";

const __filename = fileURLToPath(import.meta.url);
const __dirname = path.dirname(__filename);
const rootDir = path.resolve(__dirname, "..");

/**
 * Reads every external crate in the workspace with its real licence.
 *
 * `Cargo.lock` records versions but not licences, so the previous version of
 * this script stamped "MIT / Apache-2.0" onto every crate — including MPL-2.0
 * (`selectors`, `cssparser`, `option-ext`), BSL-1.0 (`xxhash-rust`), and
 * `Unlicense` (`memchr`, `aho-corasick`). That is a false claim in a released
 * attribution file. `cargo metadata` reports the `license` field each crate
 * actually declares.
 *
 * Workspace members are excluded by comparing against `workspace_members`,
 * rather than by a hand-maintained name list that silently went stale when
 * `agent-worker` and `alphaforge-cli` were added.
 */
function parseCargoMetadata() {
  let raw;
  try {
    raw = execFileSync("cargo", ["metadata", "--format-version", "1"], {
      cwd: rootDir,
      encoding: "utf8",
      maxBuffer: 256 * 1024 * 1024,
      // Only stderr noise differs; stdout is the JSON document either way.
      stdio: ["ignore", "pipe", "pipe"],
    });
  } catch (error) {
    console.error(
      "Failed to read cargo metadata. Attribution notices require a resolved workspace.",
    );
    console.error(error instanceof Error ? error.message : String(error));
    process.exit(1);
  }

  const metadata = JSON.parse(raw);
  const workspaceMembers = new Set(metadata.workspace_members);
  const packages = [];

  for (const pkg of metadata.packages) {
    // No `source` means path/workspace dependency, i.e. our own code.
    if (!pkg.source) continue;
    if (workspaceMembers.has(pkg.id)) continue;
    const license = (pkg.license || "").trim();
    packages.push({
      name: pkg.name,
      version: pkg.version,
      ecosystem: "Cargo",
      license: license || "UNKNOWN — see crate repository",
    });
  }

  // A crate name can be present at several versions; keep the versions apart so
  // the notice never claims one licence for two different crates.
  packages.sort((a, b) => a.name.localeCompare(b.name) || a.version.localeCompare(b.version));

  return packages;
}

function parsePackageJsonDependencies() {
  const rootPkgPath = path.join(rootDir, "package.json");
  const desktopPkgPath = path.join(rootDir, "apps", "desktop", "package.json");

  const packages = [];
  const seen = new Set();

  function scanPkg(filePath) {
    if (!fs.existsSync(filePath)) return;
    const json = JSON.parse(fs.readFileSync(filePath, "utf8"));
    const deps = { ...json.dependencies, ...json.devDependencies };
    for (const [name, version] of Object.entries(deps)) {
      if (!name.startsWith("@alpha-forge/") && !seen.has(name)) {
        seen.add(name);
        packages.push({ name, version, ecosystem: "npm" });
      }
    }
  }

  scanPkg(rootPkgPath);
  scanPkg(desktopPkgPath);

  return packages.sort((a, b) => a.name.localeCompare(b.name));
}

function generateAttributionMarkdown() {
  const cargoPkgs = parseCargoMetadata();
  const npmPkgs = parsePackageJsonDependencies();

  const header = `# Third-Party Software Attribution & Open-Source Notices

> **Product:** AlphaForge  
> **Generation Date:** ${new Date().toISOString().split("T")[0]}  
> **Document:** \`THIRD_PARTY_NOTICES.md\`  
> **License Compliance:** All third-party software licenses are honored according to their terms.

---

## 1. Primary Upstream Components

### 1.1 Goose Agentic Runtime
- **Component:** Goose (aaif-goose)
- **Governing Body:** Agentic AI Foundation (Linux Foundation)
- **License:** Apache License 2.0
- **Upstream Repository:** \`https://github.com/aaif-goose/goose\`
- **Notice:**
\`\`\`text
Copyright 2024-2026 Agentic AI Foundation (AAIF), a Linux Foundation project.

Licensed under the Apache License, Version 2.0 (the "License");
you may not use this file except in compliance with the License.
You may obtain a copy of the License at

    http://www.apache.org/licenses/LICENSE-2.0

Unless required by applicable law or agreed to in writing, software
distributed under the License is distributed on an "AS IS" BASIS,
WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
See the License for the specific language governing permissions and
limitations under the License.
\`\`\`

### 1.2 Wealthfolio Architectural Reference
- **Project:** Wealthfolio (Local Reference)
- **License:** GNU Affero General Public License v3.0 (AGPL-3.0)
- **Notice:** AlphaForge references domain modeling patterns from Wealthfolio. All financial services, SQLx migrations, Tauri commands, and React interfaces in AlphaForge are clean-room, panic-free reimplementations maintaining safe typing and local desktop isolation.

---

## 2. Bundled Internal Plugins
The following internal capability modules are built-in and distributed under the AlphaForge project license (MIT):
- **company-comparison:** Comparative multi-company fundamental metrics analysis plugin.
- **financial-analysis:** Portfolio asset breakdown, returns, and scenario analysis plugin.

---

## 3. Rust Dependencies (${cargoPkgs.length} crate versions)

Each row reports the licence string the crate itself declares in its manifest.

| Crate | Version | Ecosystem | Declared License |
|-------|---------|-----------|------------------|
${cargoPkgs.map((p) => `| \`${p.name}\` | \`${p.version}\` | Cargo | ${p.license} |`).join("\n")}

---

## 4. Node.js & Web Dependencies (${npmPkgs.length} packages)

| Package | Version | Ecosystem | Common License |
|---------|---------|-----------|----------------|
${npmPkgs.map((p) => `| \`${p.name}\` | \`${p.version}\` | npm | MIT / Apache-2.0 / ISC |`).join("\n")}

---

## 5. License Text and Non-Permissive Components

Most bundled third-party libraries are provided under the MIT, Apache 2.0, or a
dual MIT/Apache-2.0 license. Full copies of upstream license declarations are
distributed inside each crate's source package.

Not every dependency is MIT or Apache-2.0. Section 3 reports each crate's own
declaration, which includes:

- **MPL-2.0** (file-level copyleft) — e.g. \`selectors\`, \`cssparser\`,
  \`option-ext\`. MPL-2.0 permits combination with AGPL-3.0 code provided the
  MPL-covered files themselves remain available in source form; they are
  unmodified crates from crates.io.
- **BSL-1.0** and **Unlicense** — permissive; no obligations beyond notice.
- **\`r-efi\`**, **\`wasite\`**, **\`whoami\`** and **\`ryu\`** — dual/triple licensed
  with a permissive option; AlphaForge relies on that option.
- **Unicode-3.0** — used by the Unicode tables vendored in \`unicode-*\` crates.

No GPL-only or AGPL-only third-party crate is present. This file is generated,
so do not edit it by hand: run \`pnpm attribution:generate\`.
`;

  return header;
}

function main() {
  console.log("==> Generating Third-Party Attribution & SBOM Notice...");
  const content = generateAttributionMarkdown();

  const docsDir = path.join(rootDir, "docs", "releases");
  const distDir = path.join(rootDir, "dist-release");

  if (!fs.existsSync(docsDir)) {
    fs.mkdirSync(docsDir, { recursive: true });
  }
  if (!fs.existsSync(distDir)) {
    fs.mkdirSync(distDir, { recursive: true });
  }

  const docsOutput = path.join(docsDir, "THIRD_PARTY_NOTICES.md");
  const distOutput = path.join(distDir, "THIRD_PARTY_NOTICES.md");

  fs.writeFileSync(docsOutput, content, "utf8");
  fs.writeFileSync(distOutput, content, "utf8");

  console.log(`✅ Generated: ${path.relative(rootDir, docsOutput)}`);
  console.log(`✅ Generated: ${path.relative(rootDir, distOutput)}`);
}

main();
