// Screening by two researchers, exchanged as files.
import { call } from "./api";
import type { Agreement } from "./apiAudit";
import type { Decision, Reason } from "./screeningTypes";

export interface DualConflict {
  paperId: number;
  title: string;
  year: number | null;
  abstractText: string | null;
  first: Decision;
  firstReason: Reason | "";
  firstNote: string;
  second: Decision;
  secondReason: Reason | "";
  secondNote: string;
}

export interface DualState {
  /** "" when the project takes no part in a screening by two researchers. */
  role: "first" | "second" | "";
  /** Percent of the collection that was sent. */
  share: number;
  total: number;
  /** Documents of the set screened in this project. */
  done: number;
  received: number;
  agreement: Agreement | null;
  differing: number;
  settled: number;
  conflicts: DualConflict[];
}

export interface SavedFile {
  file: string;
  count: number;
}

export const SHARES = [100, 25, 10];

export const dualState = () => call<DualState>("dual_state");
/** With `share` a new set is drawn first; null saves the current set again. */
export const dualSend = (share: number | null) => call<SavedFile | null>("dual_send", { share });
export const dualReturn = () => call<SavedFile | null>("dual_return");
export const dualOpen = () => call<{ kind: "task" | "result"; count: number } | null>("dual_open");
export const dualResolve = (paperId: number, decision: Decision) => call<DualState>("dual_resolve", { paperId, decision });
