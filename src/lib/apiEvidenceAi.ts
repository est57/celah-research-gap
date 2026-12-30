// Completing the evidence map with AI: what would be sent, sending it, and undoing it.
import { call } from "./api";

export interface EvidenceAiPreview {
  provider: string;
  label: string;
  /** Documents this run sends; at most 30. */
  papers: number[];
  /** Every document still waiting, those included. */
  waiting: number;
  withoutAbstract: number;
  words: number;
  costUsd: number;
}

export interface EvidenceAiOutcome {
  read: number;
  /** Readings, counted per document and aspect. */
  listed: number;
  other: number;
  none: number;
  rejected: number;
  waiting: number;
  error: string | null;
}

export const evidenceAiPreview = (row: number, col: number, within: number | null) =>
  call<EvidenceAiPreview>("evidence_ai_preview", { row, col, within });
/** Sends the previewed documents to the provider named in the preview. */
export const evidenceAiFill = (row: number, col: number, within: number | null, p: EvidenceAiPreview) =>
  call<EvidenceAiOutcome>("evidence_ai_fill", { row, col, within, papers: p.papers, provider: p.provider });
export const clearEvidenceAi = (axes: number[]) => call<number>("clear_evidence_ai", { axes });
