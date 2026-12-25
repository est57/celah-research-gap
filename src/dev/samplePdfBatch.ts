// Sample results of attaching many PDFs, for the browser preview only (npm run dev without Tauri).
// Imported lazily behind import.meta.env.DEV, so it is left out of production builds. Made-up data.
import type { BatchItem } from "../lib/pdfBatch";

const doc = (id: number, title: string, hasPdf = false) => ({ id, title, year: 2020 + id, hasPdf, aiRead: false });
const item = (key: number, file: string, status: BatchItem["status"], rest: Partial<BatchItem> = {}): BatchItem =>
  ({ key, file, status, candidates: [], quotes: 0, error: null, pages: null, pick: false, ai: null, ...rest });

export const SAMPLE_PDF_BATCH: BatchItem[] = [
  item(-7, "contoh-pneumonia-anak.pdf", "attached", {
    candidates: [doc(5, "Contoh: deteksi pneumonia pada anak")], quotes: 3, ai: { status: "done", outcome: { info: null, filled: 4, kept: 1, dropped: 0 }, error: null },
  }),
  item(-6, "contoh-tinyml-batuk.pdf", "attached", { candidates: [doc(6, "Contoh: TinyML untuk suara batuk")], quotes: 2, pages: ["Contoh"], pick: true }),
  item(-5, "Contoh - 2021 - Skrining TB pada rontgen dada.pdf", "attached", { candidates: [doc(1, "Contoh: skrining TB pada rontgen dada dengan deep learning")], quotes: 4, pages: ["Contoh"], pick: true }),
  item(-4, "contoh-1-s2.0-S0010482521000123-main.pdf", "unsure", {
    candidates: [doc(2, "Contoh: klasifikasi suara batuk dengan transformer untuk skrining penyakit paru di layanan primer"), doc(3, "Contoh: klasifikasi suara batuk", true)],
  }),
  item(-3, "contoh-versi-baru.pdf", "exists", { candidates: [doc(4, "Contoh: segmentasi paru dengan U-Net", true)] }),
  item(-2, "contoh-panduan-kampus.pdf", "none"),
  item(-1, "contoh-pindaian.pdf", "failed", { error: "PDF ini tidak memuat teks yang dapat dibaca; kemungkinan hasil pindaian" }),
];
