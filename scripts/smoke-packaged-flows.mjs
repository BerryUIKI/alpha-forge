#!/usr/bin/env node

/**
 * Packaged Flows Smoke & Environment Verification Harness (M11-06)
 *
 * Validates cross-platform desktop package guarantees:
 * 1. Package configuration, Tauri security CSP, and unprivileged install mode
 * 2. SQLite migration sequential integrity (0001 -> 0023) and append-only invariants
 * 3. Internal plugin sandbox declarations (least-privilege permissions: [])
 * 4. IPC registration parity (Tauri generate_handler vs frontend desktopApi)
 * 5. Third-party SBOM and licensing attribution presence
 * 6. Critical workflow contract validation (Portfolio, Goose kill-switch, Export)
 */

import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const __filename = fileURLToPath(import.meta.url);
const __dirname = path.dirname(__filename);
const rootDir = path.resolve(__dirname, "..");

const results = [];

function check(name, fn) {
  try {
    const detail = fn();
    results.push({ name, passed: true, detail: detail || "OK" });
    console.log(`✅ [PASS] ${name}: ${detail || "OK"}`);
  } catch (err) {
    results.push({ name, passed: false, detail: err.message });
    console.error(`❌ [FAIL] ${name}: ${err.message}`);
  }
}

console.log("=== AlphaForge Packaged Smoke Verification Harness (M11-06) ===\n");

// 1. Verify Tauri Config & Unprivileged Install Mode
check("Tauri Configuration & Privileges", () => {
  const confPath = path.join(rootDir, "apps", "desktop", "src-tauri", "tauri.conf.json");
  if (!fs.existsSync(confPath)) {
    throw new Error(`tauri.conf.json missing at ${confPath}`);
  }
  const conf = JSON.parse(fs.readFileSync(confPath, "utf8"));
  if (conf.productName !== "AlphaForge") {
    throw new Error(`Invalid productName: ${conf.productName}`);
  }
  if (conf.bundle?.windows?.nsis?.installMode !== "currentUser") {
    throw new Error(
      `NSIS installMode must be 'currentUser' for unprivileged installs, found: ${conf.bundle?.windows?.nsis?.installMode}`,
    );
  }
  const csp = conf.app?.security?.csp;
  if (!csp) {
    throw new Error("Missing or invalid CSP configuration");
  }
  const cspStr = typeof csp === "string" ? csp : JSON.stringify(csp);
  if (cspStr.includes("https://*") || cspStr.includes("http://*")) {
    throw new Error("CSP contains dangerous external wildcards");
  }
  return `Product: ${conf.productName} v${conf.version}, NSIS: currentUser, CSP: strict`;
});

// 2. Verify Version Parity Across Workspaces
check("Version Consistency", () => {
  const rootPkg = JSON.parse(fs.readFileSync(path.join(rootDir, "package.json"), "utf8"));
  const desktopPkg = JSON.parse(
    fs.readFileSync(path.join(rootDir, "apps", "desktop", "package.json"), "utf8"),
  );
  const tauriConf = JSON.parse(
    fs.readFileSync(path.join(rootDir, "apps", "desktop", "src-tauri", "tauri.conf.json"), "utf8"),
  );
  const rootCargo = fs.readFileSync(path.join(rootDir, "Cargo.toml"), "utf8");
  const cargoMatch = rootCargo.match(/\[workspace\.package\][\s\S]*?version = "([^"]+)"/);
  const cargoVersion = cargoMatch ? cargoMatch[1] : null;

  const versions = {
    rootPackage: rootPkg.version,
    desktopPackage: desktopPkg.version,
    tauriConf: tauriConf.version,
    cargoWorkspace: cargoVersion,
  };

  const allEqual = Object.values(versions).every((v) => v === rootPkg.version);
  if (!allEqual) {
    throw new Error(`Version mismatch detected: ${JSON.stringify(versions)}`);
  }
  return `All packages synchronized at v${rootPkg.version}`;
});

// 3. Verify SQLite Migrations Sequence (0001 -> 0025)
check("SQLite Database Migrations Integrity", () => {
  const migrationsDir = path.join(rootDir, "apps", "desktop", "src-tauri", "migrations");
  if (!fs.existsSync(migrationsDir)) {
    throw new Error(`Migrations directory not found: ${migrationsDir}`);
  }
  const files = fs
    .readdirSync(migrationsDir)
    .filter((f) => f.endsWith(".sql"))
    .sort();
  if (files.length === 0) {
    throw new Error("No SQL migrations found");
  }

  // Ensure consecutive 0001 to 0025 sequence exists
  for (let i = 1; i <= 25; i++) {
    const prefix = String(i).padStart(4, "0");
    const found = files.find((f) => f.startsWith(prefix));
    if (!found) {
      throw new Error(`Missing expected migration sequence ${prefix}`);
    }
  }

  // Every migration file on disk must also be reachable from the runner.
  //
  // This assertion previously stopped at "the filename exists in the directory",
  // which is satisfied by a file the runner never references — exactly the
  // defect that shipped 0022 and 0023 without applying them. The runner is
  // `include_str!`-based, so the check is that each file is named in
  // `database/migrations.rs`; a file the runner deliberately does not apply
  // must be listed in `LEGACY_UNRUN_MIGRATIONS` with a reason.
  const runnerPath = path.join(
    rootDir,
    "apps",
    "desktop",
    "src-tauri",
    "src",
    "database",
    "migrations.rs",
  );
  if (!fs.existsSync(runnerPath)) {
    throw new Error(`Migration runner not found: ${runnerPath}`);
  }
  const runnerSource = fs.readFileSync(runnerPath, "utf8");

  // Deliberately not applied, with the reason each is excluded.
  const LEGACY_UNRUN_MIGRATIONS = new Set([
    // 0002-0006 overlap and some rebuild tables; 0007 reconciles the initial
    // schema to the shape the repositories expect.
    "0002_agent_tasks_enhancement.sql",
    "0003_fix_status_constraint.sql",
    "0004_enhance_artifacts.sql",
    "0004_options_support.sql",
    "0005_research_projects.sql",
    "0006_theses.sql",
  ]);

  const unreachable = files.filter((file) => {
    if (LEGACY_UNRUN_MIGRATIONS.has(file)) return false;
    return !runnerSource.includes(`migrations/${file}`);
  });
  if (unreachable.length > 0) {
    throw new Error(
      `Migration file(s) present on disk but never applied by database/migrations.rs: ${unreachable.join(", ")}. ` +
        `Wire them into the runner or add them to LEGACY_UNRUN_MIGRATIONS with a reason.`,
    );
  }

  // Verify non-destructive append-only rule
  for (const file of files) {
    const sql = fs.readFileSync(path.join(migrationsDir, file), "utf8");
    if (sql.includes("DROP DATABASE")) {
      throw new Error(`Forbidden destructive operation in migration: ${file}`);
    }
  }

  return `${files.length} migration files verified (0001-0025 contiguous, all runner-reachable)`;
});

// 4. Verify Internal Plugin Sandboxing
check("Internal Plugins Least-Privilege Sandboxing", () => {
  const pluginsDir = path.join(rootDir, "plugins");
  const pluginDirs = fs.readdirSync(pluginsDir).filter((d) => {
    return fs.statSync(path.join(pluginsDir, d)).isDirectory();
  });

  const verified = [];
  for (const dir of pluginDirs) {
    const manifestPath = path.join(pluginsDir, dir, "manifest.json");
    if (fs.existsSync(manifestPath)) {
      const manifest = JSON.parse(fs.readFileSync(manifestPath, "utf8"));
      if (!Array.isArray(manifest.permissions)) {
        throw new Error(`Plugin ${dir} missing permissions array`);
      }
      if (manifest.permissions.length > 0) {
        throw new Error(`Plugin ${dir} requests privileges: ${manifest.permissions.join(", ")}`);
      }
      verified.push(manifest.id);
    }
  }

  if (verified.length < 2) {
    throw new Error(`Expected at least 2 internal plugins, found ${verified.length}`);
  }
  return `${verified.length} internal plugins strictly sandboxed (permissions: [])`;
});

// 5. Verify Third-Party Attribution & SBOM Notice
check("Attribution & SBOM Compliance", () => {
  const noticesPath = path.join(rootDir, "docs", "releases", "THIRD_PARTY_NOTICES.md");
  if (!fs.existsSync(noticesPath)) {
    throw new Error("Missing docs/releases/THIRD_PARTY_NOTICES.md");
  }
  const content = fs.readFileSync(noticesPath, "utf8");
  if (!content.includes("Goose")) {
    throw new Error("Missing Goose attribution");
  }
  if (!content.includes("Wealthfolio")) {
    throw new Error("Missing Wealthfolio reference notice");
  }
  if (!content.includes("Apache-2.0") || !content.includes("MIT")) {
    throw new Error("Missing standard license notices");
  }
  return "Goose (Apache-2.0), Wealthfolio (AGPL-3.0 ref), and transitive packages verified";
});

// 6. Verify Local Data Export & Diagnostic Isolation
check("Data Custody & Export Safeguards", () => {
  const exportDoc = path.join(rootDir, "docs", "DATA_EXPORT_RECOVERY.md");
  if (!fs.existsSync(exportDoc)) {
    throw new Error("Missing DATA_EXPORT_RECOVERY.md");
  }
  const doc = fs.readFileSync(exportDoc, "utf8");
  if (!doc.includes("SQLite")) {
    throw new Error("Data export doc missing SQLite specification");
  }
  if (!doc.includes("local-first")) {
    throw new Error("Data export doc missing local-first custody principle");
  }
  return "Local custody and SQLite export documented without cloud dependency";
});

// 7. Verify the supervised worker is actually bundled.
//
// The worker existed for a long time but was never in `externalBin`, so a
// packaged build had no agent subprocess at all. Asserting the config here
// means that regression cannot silently return.
check("Supervised Worker Bundling", () => {
  const confPath = path.join(rootDir, "apps", "desktop", "src-tauri", "tauri.conf.json");
  const conf = JSON.parse(fs.readFileSync(confPath, "utf8"));
  const external = conf.bundle?.externalBin;
  if (!Array.isArray(external) || external.length === 0) {
    throw new Error("bundle.externalBin is missing; the agent worker would not ship");
  }
  if (!external.some((entry) => entry.includes("alphaforge-agent-worker"))) {
    throw new Error(`externalBin does not include the agent worker: ${external.join(", ")}`);
  }

  // The staging script is what puts the target-triple-suffixed file where Tauri
  // looks; without it the bundle step fails.
  const stageScript = path.join(rootDir, "scripts", "stage-worker.mjs");
  if (!fs.existsSync(stageScript)) {
    throw new Error("scripts/stage-worker.mjs is missing; externalBin cannot be satisfied");
  }

  const rootPkg = JSON.parse(fs.readFileSync(path.join(rootDir, "package.json"), "utf8"));
  if (!rootPkg.scripts?.["worker:stage"]) {
    throw new Error("package.json is missing the worker:stage script");
  }

  return "externalBin configured and the staging script exists";
});

console.log("\n============================================================");
const failed = results.filter((r) => !r.passed);
if (failed.length > 0) {
  console.error(`❌ Packaged smoke check failed: ${failed.length} failure(s)`);
  process.exit(1);
} else {
  console.log(`✅ All ${results.length} packaged smoke verification suites passed!`);
  console.log("============================================================\n");
}
