import type { Framing } from "./gapTypes";
export type CitationStyle = "apa" | "ieee";
export type ReportLanguage = "id" | "en";
export type ExportFormat = "docx" | "markdown" | "bibtex" | "ris";

export interface ReportParams {
  style: CitationStyle;
  language: ReportLanguage;
  includeVerification: boolean;
  /** References cited per gap: 5 (core evidence), 8 or 12 (more from the collection). */
  refsPerGap: 5 | 8 | 12;
}

export interface ReportParagraph {
  key: string;
  heading: string;
  text: string;
  /** Research problem, objectives and questions of a gap; absent in the methods draft. */
  framing?: Framing;
}

export interface Report {
  title: string;
  intro: string;
  paragraphs: ReportParagraph[];
  referencesTitle: string;
  references: string[];
  bibtex: string;
  ris: string;
  markdown: string;
  /** Titles of cited documents that were retracted. */
  retracted: string[];
}

export const DEFAULT_REPORT_PARAMS: ReportParams = { style: "apa", language: "id", includeVerification: true, refsPerGap: 5 };
