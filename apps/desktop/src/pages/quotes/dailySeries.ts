import type { Quote } from "@/types/financial";

export function dailySeries<T extends Pick<Quote, "day" | "id" | "created_at" | "close">>(
  rows: T[],
) {
  const days = new Map<string, T>();
  for (const row of rows) {
    const prior = days.get(row.day);
    if (
      !prior ||
      row.created_at > prior.created_at ||
      (row.created_at === prior.created_at && row.id > prior.id)
    )
      days.set(row.day, row);
  }
  const sorted = [...days.values()].sort((a, b) => a.day.localeCompare(b.day));
  let sum = 0;
  return sorted.map((quote, i) => {
    sum += Number(quote.close);
    const expired = sorted[i - 20];
    if (expired) sum -= Number(expired.close);
    return { quote, sma20: i >= 19 ? sum / 20 : null };
  });
}
