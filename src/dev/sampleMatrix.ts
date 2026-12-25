// Sample literature matrix for the browser preview only; made-up data, left out of production builds.
import type { MatrixPage } from "../lib/apiMatrix";

const NONE = [null, null, null, null, null];

export const SAMPLE_MATRIX: MatrixPage = {
  total: 3,
  rows: [
    { paperId: 1, title: "Audio spectrogram transformer for TB cough screening", year: 2025, authors: "Rahman M; Chen L; +3", source: "Contoh Jurnal",
      cells: ["This study aims to screen tuberculosis from cough sounds recorded on phones.", "Audio spectrogram transformer fine-tuned on mel spectrograms.", "Recordings from 412 patients in two clinics.", "The model achieved 0.91 AUC on the held-out set.", "However, the cohort came from one country only."],
      origin: ["pdf", "user", "ai", "pdf", "ai"],
      sources: [{ page: 2, quote: "Contoh: we aim to screen tuberculosis from cough sounds." }, null, null, { page: 7, quote: "Contoh: the model achieved 0.91 AUC on the held-out set." }, null] },
    { paperId: 2, title: "Cough audio classification for pulmonary TB triage", year: 2024, authors: "Rahman M; Chen L; +3", source: "Contoh Jurnal",
      cells: ["To evaluate cough-based triage before sputum testing.", "Gradient boosting on handcrafted acoustic features.", "", "Sensitivity reached 87% at 70% specificity.", ""],
      origin: ["draft", "draft", "draft", "draft", "draft"], sources: NONE },
    { paperId: 3, title: "Deep learning for TB screening on chest radiographs", year: 2023, authors: "Rahman M; Chen L; +3", source: "Contoh Jurnal",
      cells: ["", "Convolutional network trained on public radiograph sets.", "Two public datasets with 1,200 images.", "Accuracy of 94% on external validation.", "Performance dropped on portable devices."],
      origin: ["draft", "draft", "user", "draft", "draft"], sources: NONE },
  ],
};
