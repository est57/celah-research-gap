// Calls for retracted documents and expressions of concern (Crossref with Retraction Watch data).
import { call } from "./api";

export type Retraction = "retracted" | "concern";

export interface FlaggedDoc {
  id: number;
  title: string;
  authors: string;
  year: number | null;
  status: Retraction;
  /** ISO date of the notice. */
  noticedOn: string | null;
  hasNotice: boolean;
}

export interface RetractionStatus {
  total: number;
  /** Documents looked up and known to Crossref. */
  checked: number;
  /** Documents never looked up or due again. */
  pending: number;
  retracted: number;
  concern: number;
  lastChecked: string | null;
  /** At most 200 documents, retracted ones first. */
  flagged: FlaggedDoc[];
}

export interface RetractionRun {
  checked: number;
  remaining: number;
  error: string | null;
}

export function retractionStatus(): Promise<RetractionStatus> {
  return call<RetractionStatus>("retraction_status");
}

/** Checks one batch; `again` also re-checks documents that were checked recently. */
export function checkRetractions(again: boolean): Promise<RetractionRun> {
  return call<RetractionRun>("check_retractions", { again });
}

/** Opens the notice; the backend builds the address from the stored DOI. */
export function openRetractionNotice(id: number): Promise<void> {
  return call<void>("open_retraction_notice", { id });
}
