// Sample own theme for the browser preview (npm run dev).
import type { ThemeFit } from "../lib/ownThemeTypes";

export const SAMPLE_OWN_THEMES: ThemeFit[] = [
  {
    id: 1, name: "Riset saya TinyML", documents: 14,
    terms: [
      { term: "tinyml", own: 9, collection: 41 }, { term: "keyword spotting", own: 6, collection: 12 },
      { term: "microcontroller", own: 5, collection: 33 }, { term: "quantization", own: 4, collection: 27 },
    ],
    collectionDocs: 68, collectionTotal: 553, recentShare: 0.62,
    links: [
      { keyword: "tuberculosis", docs: 210, together: 0, expected: 25.8 },
      { keyword: "chest x-ray", docs: 120, together: 1, expected: 14.8 },
      { keyword: "cough sound", docs: 96, together: 2, expected: 11.8 },
    ],
  },
];
