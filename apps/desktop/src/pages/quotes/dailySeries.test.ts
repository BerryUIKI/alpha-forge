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
