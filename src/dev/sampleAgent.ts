// Sample agent conversation for the browser preview only; made-up data, left out of production builds.
import type { AgentRun } from "../lib/apiAgent";

export const SAMPLE_AGENT: AgentRun = {
  id: "contoh",
  prompt: "Celah riset mana yang paling layak untuk skripsi saya?",
  steps: [
    { tool: "list_gaps", label: "Mengambil kandidat celah", status: "done", summary: "12 kandidat celah" },
    { tool: "deep_check_gap", label: "Menjalankan uji mendalam celah", status: "done", summary: "Celah sebagian terjawab, kelayakan 0,60" },
    { tool: "deep_check_gap", label: "Menjalankan uji mendalam celah", status: "done", summary: "Celah masih terbuka, kelayakan 0,72" },
  ],
  pending: null,
  answer: "**Rekomendasi: contoh celah kedua.** Dari 221 dokumen, celah ini masih terbuka dan didukung 3 dataset publik.\n\n1. **Contoh celah pertama.** Sebagian sudah dijawab oleh 11 paper terbaru.\n2. **Contoh celah kedua.** Hanya 2 paper terbaru yang membahas kombinasi ini.\n\n| Celah | Putusan | Kelayakan |\n|---|---|---:|\n| Contoh celah pertama | Sebagian terjawab | 0,60 |\n| Contoh celah kedua | Masih terbuka | 0,72 |\n\nPeriksa rinciannya di **Gap Explorer**.",
  error: null,
};
