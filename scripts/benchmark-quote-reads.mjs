// Run with Node 22.13+ from the repository root. Only synthetic, in-memory data.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { DatabaseSync } from "node:sqlite";
import { performance } from "node:perf_hooks";

const db = new DatabaseSync(":memory:");
const root = "apps/desktop/src-tauri";
db.exec(readFileSync(root + "/migrations/0016_financial_assets_quotes.sql", "utf8"));
const source = readFileSync(root + "/src/database/repositories/asset_repository.rs", "utf8");
function statement(name) {
  const sql = source.split("pub async fn " + name + "(")[1]?.split('"')[1];
  assert(sql?.startsWith("SELECT"), "Review SQL extraction for " + name);
  return db.prepare(sql);
}

const history = statement("list_for_asset");
const summaries = statement("active_summaries");
const ids = Array.from({ length: 50 }, (_, i) => String(i));
const add = db.prepare(
  "INSERT INTO assets (id,kind,quote_mode,quote_ccy) VALUES (?,'INVESTMENT','MARKET','USD')",
);
const quote = db.prepare(
  "INSERT INTO quotes(id,asset_id,day,source,close,currency,created_at,timestamp) VALUES (?,?,?,'TEST',?,'USD',?,?)",
);
db.exec("BEGIN");
for (const id of ids) {
  add.run(id);
  for (let i = 0; i < 1250; i++) {
    const timestamp = new Date(Date.UTC(2023, 0, 1 + i)).toISOString();
    quote.run(id + "-" + i, id, timestamp.slice(0, 10), String(100 + i), timestamp, timestamp);
  }
}
db.exec("COMMIT");

const full = () => ids.map((id) => history.all(id));
const selected = () => [summaries.all(), history.all("0")];
const oldRows = full();
const newRows = selected();
assert.deepEqual(newRows[1], oldRows[0]);
for (const id of ids) {
  assert.deepEqual(
    newRows[0].filter((q) => q.asset_id === id),
    oldRows[Number(id)].slice(-2).reverse(),
  );
}
for (const [name, run, rows] of [
  ["full", full, oldRows],
  ["selected", selected, newRows],
]) {
  const times = [];
  for (let i = 0; i < 30; i++) {
    const start = performance.now();
    run();
    times.push(performance.now() - start);
  }
  times.sort((a, b) => a - b);
  console.log(name, {
    queries: rows.length,
    rows: rows.reduce((n, r) => n + r.length, 0),
    jsonBytes: Buffer.byteLength(JSON.stringify(rows)),
    medianMs: (times[14] + times[15]) / 2,
    p95Ms: times[28],
  });
}
db.close();
