// Calls for PDFs attached to documents: only their text goes to the backend, page by page.
import { call } from "./api";
import type { AiProvider } from "./apiAi";
import type { MatrixColumn } from "./apiMatrix";

export interface PdfQuote {
  /** Page in the PDF file, from 1. */
  page: number;
  kind: "gap" | "limitation";
  text: string;
  /** Found by its wording, or by AI. */
  source: "rule" | "ai";
}

export interface PdfInfo {
  fileName: string;
  pages: number;
  /** False when the document's title was not found on the first pages. */
  titleFound: boolean;
  quotes: PdfQuote[];
  /** What AI read in this PDF; each answer rests on a sentence found in the PDF. */
  ai: { model: string; cells: { col: MatrixColumn; text: string; page: number; quote: string }[] } | null;
}

/** A PDF read in this window, kept only while its document is open. */
export interface LoadedPdf {
  name: string;
  pages: string[];
}

export interface PdfAiPreview {
  provider: AiProvider;
  label: string;
  /** Pages sent, from the first. */
  pages: number;
  words: number;
  /** Rough cost in US dollars. */
  costUsd: number;
  titleFound: boolean;
}

export interface PdfAiOutcome {
  info: PdfInfo | null;
  filled: number;
  kept: number;
  dropped: number;
}

/** What reading this PDF with AI would send; sends nothing. */
export function pdfAiPreview(id: number, pages: string[]): Promise<PdfAiPreview> {
  return call<PdfAiPreview>("pdf_ai_preview", { id, pages });
}

/** Sends the text to `provider` and stores the answers found in the PDF. */
export function readPdfAi(id: number, pdf: LoadedPdf, provider: AiProvider): Promise<PdfAiOutcome> {
  return call<PdfAiOutcome>("read_pdf_ai", { id, fileName: pdf.name, pages: pdf.pages, provider });
}

export interface PdfCandidate {
  id: number;
  title: string;
  year: number | null;
  hasPdf: boolean;
  /** AI has read its PDF. */
  aiRead: boolean;
}

export interface PdfMatch {
  /** "exists": the document found already has another PDF. Only "attached" stored anything. */
  status: "attached" | "exists" | "unsure" | "none";
  candidates: PdfCandidate[];
  quotes: number;
}

/** Finds the document a PDF belongs to and attaches it when that is certain. */
export function matchPdfText(fileName: string, pages: string[]): Promise<PdfMatch> {
  return call<PdfMatch>("match_pdf_text", { fileName, pages });
}

export function documentPdf(id: number): Promise<PdfInfo | null> {
  return call<PdfInfo | null>("document_pdf", { id });
}

/** `title` is the document shown; the backend refuses when `id` no longer names it. */
export function attachPdfText(id: number, title: string, fileName: string, pages: string[]): Promise<PdfInfo | null> {
  return call<PdfInfo | null>("attach_pdf_text", { id, title, fileName, pages });
}

export function removePdf(id: number): Promise<void> {
  return call<void>("remove_pdf", { id });
}
