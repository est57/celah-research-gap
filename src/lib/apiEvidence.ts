// Evidence map: two axes of the collection crossed, and the documents behind each cell.
import { call } from "./api";
import { countryName } from "./countryNames";
import type { IdeaCheck } from "./ideaTypes";

export interface AxisValue {
  id: number | null;
  name: string;
  /** Country code, on a country axis. */
  code: string | null;
  terms: string[];
}

export interface EvidenceAxis {
  id: number;
  name: string;
  kind: "terms" | "country";
  values: AxisValue[];
  /** Documents filled in by hand. */
  entries: number;
  /** Documents AI was asked about. */
  ai: number;
}

export interface EvidenceTemplate {
  id: string;
  name: string;
  note: string;
  axes: string[];
}

export interface EvidenceSetup {
  axes: EvidenceAxis[];
  templates: EvidenceTemplate[];
  /** Offered as the topic of literature checks. */
  topic: string;
}

export type CellState = "filled" | "candidate" | "pending" | "unsure" | "irrelevant";

export interface EvidenceCell {
  observed: number;
  expected: number;
  state: CellState;
  /** Key of the gap saved from this cell. */
  gap?: string;
  /** Topic last used for that gap's literature checks. */
  topic?: string;
}

export interface EvidenceMapData {
  documents: number;
  both: number;
  /** Part of `both` that rests on AI for at least one aspect. */
  byAi: number;
  onRows: number;
  onCols: number;
  minCoverage: number;
  enough: boolean;
  cells: EvidenceCell[][];
}

export type Pick = { kind: "cell"; row: number; col: number } | { kind: "unread" } | { kind: "ai" };

export interface DocPlace {
  values: number[];
  terms: string[];
  /** Sentences of the text an AI answer rests on. */
  quotes: string[];
  origin: "user" | "ai" | "text" | "author" | "";
}

export interface EvidenceDoc {
  paperId: number;
  title: string;
  year: number | null;
  authors: string;
  source: string | null;
  abstractText: string | null;
  /** On the row axis, then on the column axis. */
  places: DocPlace[];
}

export interface EvidenceDocPage {
  total: number;
  size: number;
  docs: EvidenceDoc[];
}

export const valueName = (v: AxisValue) => (v.code ? countryName(v.code) : v.name);

export const evidenceSetup = () => call<EvidenceSetup>("evidence_setup");
export const applyEvidenceTemplate = (template: string) => call<number>("apply_evidence_template", { template });
export const saveEvidenceAxis = (id: number | null, name: string, kind: EvidenceAxis["kind"], values: AxisValue[]) =>
  call<number>("save_evidence_axis", { id, name, kind, values });
export const deleteEvidenceAxis = (id: number) => call<void>("delete_evidence_axis", { id });
/** `within` is a category of a third aspect; only its documents are counted. */
export const evidenceMap = (row: number, col: number, within: number | null) => call<EvidenceMapData>("evidence_map", { row, col, within });
export const evidenceDocuments = (row: number, col: number, within: number | null, pick: Pick, page: number) =>
  call<EvidenceDocPage>("evidence_documents", { row, col, within, pick, page });
export const setEvidenceEntry = (paperId: number, axisId: number, values: number[] | null) =>
  call<void>("set_evidence_entry", { paperId, axisId, values });

/** Recent papers outside the collection that fall in both categories; `row` and `col` are category ids. */
export const checkEvidenceCell = (row: number, col: number, topic: string) => call<IdeaCheck>("check_evidence_cell", { row, col, topic });
/** Resolves to the key of the gap in Gap Explorer. */
export const saveEvidenceGap = (row: number, col: number, topic: string) => call<string>("save_evidence_gap", { row, col, topic });
export const markEvidenceCell = (row: number, col: number, irrelevant: boolean) => call<void>("mark_evidence_cell", { row, col, irrelevant });
export const exportEvidenceMap = (row: number, col: number, within: number | null) => call<string | null>("export_evidence_map", { row, col, within });
