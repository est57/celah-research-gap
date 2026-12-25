// Sample quotes from an attached PDF for the browser preview only (npm run dev without Tauri).
// Imported lazily behind import.meta.env.DEV, so it is left out of production builds. Made-up data.
import type { PdfAiPreview, PdfInfo } from "../lib/apiPdf";

export const SAMPLE_PDF: PdfInfo = {
  fileName: "contoh-skrining-tb.pdf", pages: 12, titleFound: true,
  quotes: [
    { page: 9, kind: "limitation", text: "Contoh: penelitian ini memiliki keterbatasan karena data hanya berasal dari satu rumah sakit.", source: "rule" },
    { page: 10, kind: "gap", text: "Contoh: penelitian selanjutnya perlu menguji model pada rontgen dari layanan primer.", source: "ai" },
  ],
  ai: {
    model: "gpt-6.1-terra",
    cells: [
      { col: "aim", text: "Contoh: menguji skrining TB dari rontgen dada dengan deep learning.", page: 2, quote: "Contoh: this study aims to screen tuberculosis on chest radiographs." },
      { col: "result", text: "Contoh: AUC 0,91 pada 1.240 radiograf uji.", page: 7, quote: "Contoh: the model achieved an AUC of 0.91 on the held-out set." },
    ],
  },
};

export const SAMPLE_PREVIEW: PdfAiPreview = { provider: "openai", label: "OpenAI", pages: 10, words: 6240, costUsd: 0.034, titleFound: false };
