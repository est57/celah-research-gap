// AI audit, blind agreement check (Cohen's kappa) and the replication package.
import { call } from "./api";

export interface Agreement {
  /** [[both include, AI include only], [human include only, both exclude]] */
  table: [[number, number], [number, number]];
  n: number;
  observed: number;
  expected: number;
  kappa: number;
  strength: "poor" | "slight" | "fair" | "moderate" | "substantial" | "almost perfect";
}

export interface AiUsage {
  suggestions: number;
  suggestInclude: number;
  suggestExclude: number;
  suggestUnsure: number;
  decided: number;
  followed: number;
  matrixAiCells: number;
  /** Part of matrixAiCells: filled from the full text of attached PDFs. */
  matrixPdfCells: number;
  matrixUserCells: number;
  pdfReads: number;
  /** Documents AI sorted into the evidence map, per aspect, and those refused for want of a real quote. */
  evidenceReads: number;
  evidenceRejected: number;
  vectors: number;
  drafts: number;
  deepChecks: number;
  conflicts: number;
  agentRuns: number;
  agentSteps: number;
  agentApproved: number;
  agentDeclined: number;
  agreement: Agreement | null;
  agreementUnsure: number;
  usedModels: string[];
  /** Some results were made before Celah stored the model name. */
  modelsUnrecorded: boolean;
  firstUse: string | null;
  lastUse: string | null;
}

export interface BlindDoc {
  paperId: number;
  title: string;
  year: number | null;
  abstractText: string | null;
}

export interface AgreementState {
  sampled: number;
  decided: number;
  unsure: number;
  available: number;
  next: BlindDoc | null;
  result: Agreement | null;
}

export const aiAudit = () => call<{ usage: AiUsage; methods: string }>("ai_audit");
export const agreementState = () => call<AgreementState>("agreement_state");
export const agreementStart = (size: number) => call<AgreementState>("agreement_start", { size });
export const agreementDecide = (paperId: number, decision: "include" | "exclude") => call<AgreementState>("agreement_decide", { paperId, decision });
export const exportReplication = () => call<string | null>("export_replication");
