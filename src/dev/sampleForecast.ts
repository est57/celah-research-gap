// Sample topic forecast for the browser preview only; made-up data, left out of production builds.
import type { Forecast, KeywordForecast } from "../lib/apiDeep";

const totals = [168, 272, 425, 669];
const k = (label: string, counts: number[], growth: number, citationRatio: number, status: KeywordForecast["status"], share: number): KeywordForecast => ({
  label, counts, growth, citationRatio, status, confident: status !== "early", documents: counts.reduce((a, b) => a + b, 0) + 4, years: [2022, 2023, 2024, 2025],
  shares: counts.map((c, i) => c / totals[i]),
  next: [{ year: 2026, share, low: share * 0.5, high: Math.min(1, share * 1.9) }, { year: 2027, share: share * 1.3, low: share * 0.4, high: Math.min(1, share * 2.6) }],
});

export const SAMPLE_FORECAST: Forecast = {
  from: 2022, to: 2025, totals,
  keywords: [
    k("Contoh: federated learning", [3, 4, 18, 52], 0.64, 1.1, "rising", 0.113),
    k("Contoh: intrusion detection", [1, 2, 8, 27], 0.71, 1.1, "rising", 0.062),
    k("Contoh: spiking neural network", [2, 3, 5, 8], 0.05, 1.8, "early", 0.013),
    k("Contoh: firmware", [4, 2, 3, 3], -0.39, 0.6, "falling", 0.003),
  ],
};
