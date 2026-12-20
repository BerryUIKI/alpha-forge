import { it, expect } from "vitest";
import { dailySeries } from "./dailySeries";
it("resolves competing sources before the 20-day window and before cropping", () => {
  const rows = Array.from({ length: 21 }, (_, i) => ({
    day: String(i + 1).padStart(2, "0"),
    id: "a",
    created_at: "1",
    close: String(i + 1),
  }));
  const series = dailySeries([
    ...rows.reverse(),
    { day: "21", id: "b", created_at: "2", close: "41" },
  ]);
  expect(series).toHaveLength(21);
  expect(series[18]?.sma20).toBeNull();
  expect(series.slice(-2).map((d) => d.sma20)).toEqual([10.5, 12.5]);
});

it("marks insufficient history before 20 distinct days", () => {
  const rows = Array.from({ length: 19 }, (_, i) => ({
    day: `2026-01-${String(i + 1).padStart(2, "0")}`,
    id: "a",
    created_at: "1",
    close: String(i + 1),
  }));
  const series = dailySeries(rows);
  expect(series).toHaveLength(19);
  expect(series.every((d) => d.sma20 === null)).toBe(true);
});

it("computes SMA20 over full history so the same date is stable across ranges", () => {
  const rows = Array.from({ length: 30 }, (_, i) => ({
    day: `2026-01-${String(i + 1).padStart(2, "0")}`,
    id: "a",
    created_at: "1",
    close: String(i + 1),
  }));
  const series = dailySeries(rows);
  const day20 = series[19]!;
  const day21 = series[20]!;
  const day30 = series[29]!;

  // A 1W or 1M slice is cropped after this computation, so the value for any
  // date is identical wherever the chart window starts.
  expect(day20.sma20).toBe(10.5);
  expect(day21.sma20).toBe(11.5);
  expect(day30.sma20).toBe(20.5);
});

it("uses 20 trading observations when the calendar has gaps", () => {
  const rows = [
    { day: "2026-01-01", id: "a", created_at: "1", close: "10" },
    { day: "2026-01-02", id: "a", created_at: "1", close: "20" },
    // 2026-01-03 missing
    ...Array.from({ length: 18 }, (_, i) => ({
      day: `2026-01-${String(i + 4).padStart(2, "0")}`,
      id: "a",
      created_at: "1",
      close: "30",
    })),
  ];
  const series = dailySeries(rows);
  // 20 distinct observed days: only the last row has a full SMA20 window.
  expect(series).toHaveLength(20);
  expect(series[18]?.sma20).toBeNull();
  expect(series[19]?.sma20).toBe(28.5);
});
