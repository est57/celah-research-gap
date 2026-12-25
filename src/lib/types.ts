import type { Retraction } from "./apiRetractions";
export type DocType = "article" | "review" | "preprint" | "book-chapter" | "proceedings";
export type SourceId = "openalex" | "semantic_scholar" | "crossref" | "pubmed" | "europe_pmc" | "arxiv" | "scopus";
export type ServiceId = "openalex" | "semantic_scholar" | "ncbi" | "unpaywall" | "scopus" | "scopus_token" | "openai" | "gemini" | "deepseek";

export interface SearchInput {
  query: string;
  yearFrom: number;
  yearTo: number;
  docType: DocType | null;
  maxResults: number;
  sources: SourceId[];
}

export interface ImportReport {
  fetched: number;
  inserted: number;
  duplicates: number;
}

export interface SourceReport extends ImportReport {
  source: string;
  error: string | null;
}

export interface FileImportReport extends ImportReport {
  origin: string;
  /** Duplicates whose stored copy gained a reference list, abstract or keywords. */
  completed: number;
}

export interface PaperRow {
  id: number;
  title: string;
  authors: string;
  year: number | null;
  sourceName: string | null;
  docType: string | null;
  citedBy: number;
  origin: string;
  /** The researcher's tags, "a; b", and whether a note is written. */
  tags: string | null;
  hasNote: boolean;
  /** Set when the document was retracted or its publisher raised a concern. */
  retraction: Retraction | null;
  /** A PDF was attached and read. */
  hasPdf: boolean;
}

export interface PaperPage {
  items: PaperRow[];
  total: number;
}

export interface ListInput {
  filter: string | null;
  /** One of the researcher's tags, exact match. */
  tag: string | null;
  limit: number;
  offset: number;
}

export interface OriginCount {
  origin: string;
  count: number;
}

export interface FieldStat {
  tag: string;
  label: string;
  missing: number;
}

export interface KeyStatus {
  configured: boolean;
  hint: string | null;
}

export interface CollectionStats {
  total: number;
  /** A collection filter is active; `analyzed` documents pass it. */
  filtered: boolean;
  analyzed: number;
  origins: OriginCount[];
  fields: FieldStat[];
}
