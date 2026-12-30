// Sample evidence map for the browser preview only; made-up data, left out of production builds.
import type { EvidenceAiPreview } from "../lib/apiEvidenceAi";
import type { AxisValue, CellState, EvidenceAxis, EvidenceDocPage, EvidenceMapData, EvidenceSetup } from "../lib/apiEvidence";

const value = (id: number, name: string, terms: string, code: string | null = null): AxisValue => ({ id, name, code, terms: terms ? terms.split("|") : [] });

const AXES: EvidenceAxis[] = [
  { id: 1, name: "Metode penelitian", kind: "terms", entries: 3, ai: 18, values: [
    value(11, "Eksperimen", "experiment*|eksperimen*"), value(12, "Survei dan kuesioner", "survey*|survei|kuesioner"),
    value(13, "Wawancara dan observasi", "interview*|qualitative|wawancara"), value(14, "Tinjauan pustaka", "literature review|studi literatur"),
    value(15, "Pembelajaran mesin", "machine learning|deep learning")] },
  { id: 2, name: "Objek penelitian", kind: "terms", entries: 0, ai: 0, values: [
    value(21, "Individu dan masyarakat", "community|masyarakat"), value(22, "Pelajar dan pengajar", "student*|siswa"),
    value(23, "Pasien dan tenaga kesehatan", "patient*|pasien"), value(24, "Perusahaan dan organisasi", "firm|perusahaan"),
    value(25, "Pemerintah dan kebijakan", "policy|kebijakan"), value(26, "Teks, karya, dan media", "novels|naskah")] },
  { id: 3, name: "Lokasi", kind: "country", entries: 0, ai: 0, values: [
    value(31, "India", "", "IN"), value(32, "China", "", "CN"), value(33, "Indonesia", "", "ID"), value(34, "South Africa", "", "ZA")] },
];

export const SAMPLE_SETUP: EvidenceSetup = {
  topic: "contoh topik",
  axes: AXES,
  templates: [
    { id: "general", name: "Umum", note: "Semua bidang", axes: ["Metode penelitian", "Objek penelitian", "Lokasi", "Fokus hasil"] },
    { id: "social", name: "Sosial dan pendidikan", note: "Pendidikan, manajemen, psikologi, ilmu sosial", axes: ["Pendekatan penelitian", "Partisipan", "Lokasi", "Variabel hasil"] },
    { id: "health", name: "Kesehatan", note: "Kedokteran, keperawatan, kesehatan masyarakat", axes: ["Desain studi", "Populasi", "Lokasi", "Luaran"] },
    { id: "engineering", name: "Teknik dan komputer", note: "Rekayasa, informatika, data", axes: ["Teknik yang dipakai", "Bidang penerapan", "Jenis data", "Ukuran evaluasi"] },
  ],
};

/** A table in the shape of the two axes; with Lokasi it shows low coverage. */
export function sampleMap(row: number, col: number, within: number | null = null): EvidenceMapData {
  const size = (id: number) => AXES.find((a) => a.id === id)?.values.length ?? 0;
  const enough = row !== 3 && col !== 3;
  const cells = Array.from({ length: size(row) }, (_, i) => Array.from({ length: size(col) }, (_, j) => {
    const expected = Math.round((within === null ? 180 : 70) / (1 + i + j * 1.7)) / 10;
    const observed = Math.round((expected * ((i * 7 + j * 5) % 9)) / 5);
    const state: CellState = i === 1 && j === 0 ? "irrelevant" : expected < 3 ? "unsure" : observed > expected / 2 ? "filled" : enough ? "candidate" : "pending";
    return { observed, expected, state, gap: i === 0 && j === 0 ? "evidence:contoh:contoh:11-21" : undefined };
  }));
  return { documents: 412, both: enough ? 301 : 118, byAi: enough ? 26 : 0, onRows: 338, onCols: enough ? 356 : 131, minCoverage: 0.6, enough, cells };
}

export const SAMPLE_DOCS: EvidenceDocPage = {
  total: 28, size: 25,
  docs: [
    { paperId: 1, title: "Contoh: pembelajaran berbasis proyek di sekolah menengah", year: 2024, authors: "Contoh A; Contoh B", source: "Contoh Jurnal",
      abstractText: "Contoh abstrak. Penelitian eksperimen ini melibatkan 62 siswa dalam dua kelas.",
      places: [{ values: [11], terms: ["eksperimen"], quotes: [], origin: "text" }, { values: [22], terms: ["siswa"], quotes: [], origin: "text" }] },
    { paperId: 2, title: "Contoh: persepsi pasien terhadap layanan jarak jauh", year: 2023, authors: "Contoh C", source: "Contoh Jurnal", abstractText: null,
      places: [{ values: [12], terms: [], quotes: [], origin: "user" }, { values: [23], terms: [], quotes: ["pasien rawat jalan di dua klinik contoh"], origin: "ai" }] },
  ],
};

export const SAMPLE_AI: EvidenceAiPreview = {
  provider: "openai", label: "OpenAI", papers: Array.from({ length: 30 }, (_, i) => i + 1), waiting: 97, withoutAbstract: 14, words: 6180, costUsd: 0.09,
};
