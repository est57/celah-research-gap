import { tk } from "../i18n";
export interface SjrStatus {
  /** Distinct journals in the imported list; 0 when none is imported. */
  journals: number;
  year: number | null;
}

export interface QuartileSource {
  label: string;
  documents: number;
  /** "Q1".."Q4", or "" when neither the SJR list nor Scopus gives one. */
  quartile: string;
  /** Where the quartile comes from: the imported SJR list or the CiteScore quartile from Scopus. */
  quartileFrom: "sjr" | "scopus" | "";
  sjr: number | null;
  citescore: number | null;
  snip: number | null;
}

export interface ScopusJournalStatus {
  /** Journals with metrics from the Scopus Serial Title API. */
  journals: number;
  /** Journals of the collection with an ISSN not looked up yet. */
  pending: number;
}

export interface Quartiles {
  status: SjrStatus;
  scopus: ScopusJournalStatus;
  documents: number;
  /** Documents per quartile: Q1, Q2, Q3, Q4, then without a quartile. */
  counts: [number, number, number, number, number];
  sources: QuartileSource[];
}

export const QUARTILE_LABELS = ["Q1", "Q2", "Q3", "Q4", tk("Tanpa kuartil")] as const;
