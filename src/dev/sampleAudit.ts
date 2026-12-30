// Sample AI audit for the browser preview only; made-up data, left out of production builds.
import type { AgreementState, AiUsage } from "../lib/apiAudit";

const agreement = { table: [[22, 4], [3, 21]] as [[number, number], [number, number]], n: 50, observed: 0.86, expected: 0.5, kappa: 0.72, strength: "substantial" as const };

export const SAMPLE_USAGE: AiUsage = {
  suggestions: 250, suggestInclude: 150, suggestExclude: 80, suggestUnsure: 20, decided: 200, followed: 184,
  matrixAiCells: 145, matrixPdfCells: 20, matrixUserCells: 12, pdfReads: 5, evidenceReads: 60, evidenceRejected: 3, vectors: 2455, drafts: 3, deepChecks: 4, conflicts: 5,
  agentRuns: 6, agentSteps: 21, agentApproved: 1, agentDeclined: 0, agreement, agreementUnsure: 2,
  usedModels: ["gpt-6.1-terra", "text-embedding-3-small", "gpt-6.2-astra"], modelsUnrecorded: true, firstUse: "2026-11-30", lastUse: "2026-12-01",
};

export const SAMPLE_METHODS = "Contoh: Penyaringan judul dan abstrak dibantu model bahasa gpt-6.1-terra (OpenAI) melalui aplikasi Celah. Untuk menilai keandalan, 50 dokumen dipilih secara acak dan disaring ulang oleh peneliti tanpa melihat saran AI. Kesepakatan mencapai 86% dengan Cohen's kappa 0,72 (kategori kuat menurut Landis dan Koch).";

export const SAMPLE_AGREEMENT: AgreementState = {
  sampled: 50, decided: 50, unsure: 2, available: 250, next: null, result: agreement,
};
