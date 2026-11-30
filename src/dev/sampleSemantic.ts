// Sample semantic topics for the browser preview only; made-up data, left out of production builds.
import type { SemanticTopics } from "../lib/apiAi";

const s = (paperId: number, title: string, year: number) => ({ paperId, title, year });

export const SAMPLE_SEMANTIC: SemanticTopics = {
  documents: 180,
  collectionRecentShare: 0.42,
  topics: [
    { id: 0, size: 64, recentShare: 0.38, terms: ["chest x-ray", "deep learning", "radiograph", "cnn", "screening", "lung"],
      samples: [s(1, "Contoh: deep learning untuk skrining TB pada rontgen dada", 2022), s(2, "Contoh: ensemble CNN untuk deteksi penyakit paru", 2021), s(3, "Contoh: Grad-CAM untuk menjelaskan prediksi rontgen", 2023)] },
    { id: 1, size: 41, recentShare: 0.71, terms: ["cough sound", "audio", "smartphone", "transformer", "spectrogram"],
      samples: [s(4, "Contoh: klasifikasi suara batuk dengan transformer", 2025), s(5, "Contoh: perekaman batuk lewat ponsel di klinik", 2024), s(6, "Contoh: augmentasi data audio batuk", 2024)] },
    { id: 2, size: 33, recentShare: 0.3, terms: ["drug resistance", "genomic", "sequencing", "mutation"],
      samples: [s(7, "Contoh: deteksi TB resisten obat dari data genomik", 2021), s(8, "Contoh: prediksi resistansi dari sekuens", 2020), s(9, "Contoh: mutasi rpoB dan katG", 2019)] },
  ],
};
