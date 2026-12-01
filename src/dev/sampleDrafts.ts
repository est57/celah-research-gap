// Sample saved review drafts for the browser preview only; made-up data, left out of production builds.
import type { SavedDraft } from "../lib/apiAi";

export const SAMPLE_DRAFTS: SavedDraft[] = [
  { id: 1, title: "Contoh: Pengenalan Aktivitas Manusia", createdAt: "2026-12-01 03:10:00",
    paragraphs: ["Contoh paragraf sintesis tentang pengenalan aktivitas di perangkat tepi (Rahman et al., 2024).", "Contoh paragraf kedua yang membandingkan metode (Lee & Park, 2021)."],
    references: ["Rahman, M., Chen, L., & Ali, S. (2024). Contoh judul. Contoh Jurnal.", "Lee, K., & Park, J. (2021). Contoh judul lain. Contoh Prosiding."] },
  { id: 2, title: "Contoh: Akselerator dan MCU untuk TinyML", createdAt: "2026-12-01 03:12:00",
    paragraphs: ["Contoh paragraf tentang akselerator perangkat keras (Sadiq et al., 2024)."], references: ["Sadiq, S., Hare, J., & Lee, A. (2024). Contoh judul. Contoh Jurnal."] },
];
