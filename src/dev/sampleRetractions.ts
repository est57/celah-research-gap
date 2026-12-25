// Sample retraction warnings for the browser preview only (npm run dev without Tauri).
// Imported lazily behind import.meta.env.DEV, so it is left out of production builds. Made-up data.
import type { RetractionStatus } from "../lib/apiRetractions";

export const SAMPLE_RETRACTIONS: RetractionStatus = {
  total: 553, checked: 531, pending: 0, retracted: 1, concern: 1, lastChecked: "2026-01-12",
  flagged: [
    { id: 2, title: "Contoh: klasifikasi suara batuk dengan transformer", authors: "Rahman M; Chen L; +2", year: 2019, status: "retracted", noticedOn: "2024-12-16", hasNotice: true },
    { id: 5, title: "Contoh: Grad-CAM untuk menjelaskan prediksi rontgen", authors: "Rahman M; Chen L; +2", year: 2022, status: "concern", noticedOn: null, hasNotice: false },
  ],
};
