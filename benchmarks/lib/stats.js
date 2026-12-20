// Small number helpers for the benchmark results.

/** The value below which `p` percent of the sorted numbers fall. */
export function percentile(sorted, p) {
  if (!sorted.length) return null;
  const at = (sorted.length - 1) * p / 100;
  const low = Math.floor(at), high = Math.ceil(at);
  return sorted[low] + (sorted[high] - sorted[low]) * (at - low);
}

/** Count, middle value, tail values and extremes of a list of numbers. */
export function summary(values) {
  const sorted = Float64Array.from(values).sort();
  if (!sorted.length) return {count: 0};
  let sum = 0;
  for (const v of sorted) sum += v;
  const round = v => Math.round(v * 1000) / 1000;
  return {
    count: sorted.length,
    min: round(sorted[0]),
    median: round(percentile(sorted, 50)),
    mean: round(sum / sorted.length),
    p95: round(percentile(sorted, 95)),
    p99: round(percentile(sorted, 99)),
    max: round(sorted[sorted.length - 1])
  };
}

export function median(values) {
  return percentile(Float64Array.from(values).sort(), 50);
}
