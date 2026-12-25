// Sample screening by two researchers for the browser preview only; made-up data.
import type { DualState } from "../lib/apiDual";

export const SAMPLE_DUAL: DualState = {
  role: "first", share: 25, total: 60, done: 60, received: 60, differing: 6, settled: 4,
  agreement: { table: [[34, 4], [2, 20]], n: 60, observed: 0.9, expected: 0.533, kappa: 0.786, strength: "substantial" },
  conflicts: [
    { paperId: 11, title: "Contoh: aplikasi ponsel untuk kepatuhan minum obat pada pasien TB di layanan primer", year: 2024, abstractText: "Contoh abstrak: studi ini mengevaluasi aplikasi pengingat obat pada pasien TB.",
      first: "include", firstReason: "", firstNote: "", second: "exclude", secondReason: "topic", secondNote: "Kepatuhan obat, bukan deteksi" },
    { paperId: 12, title: "Contoh: tinjauan naratif sejarah vaksin BCG", year: 2021, abstractText: null,
      first: "exclude", firstReason: "type", firstNote: "", second: "include", secondReason: "", secondNote: "" },
  ],
};
