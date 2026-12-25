// Literature matrix: aim, method, data, result and limitation per document.
import { call } from "./api";
import { tk } from "../i18n";

export const MATRIX_COLUMNS = ["aim", "method", "data", "result", "limitation"] as const;
export type MatrixColumn = (typeof MATRIX_COLUMNS)[number];

export const MATRIX_LABEL: Record<MatrixColumn, string> = {
  aim: tk("Tujuan"),
  method: tk("Metode"),
  data: tk("Data"),
  result: tk("Hasil"),
  limitation: tk("Keterbatasan"),
};

export type CellOrigin = "user" | "pdf" | "ai" | "draft";

export interface MatrixRow {
  paperId: number;
  title: string;
  year: number | null;
  authors: string;
  source: string | null;
  /** In MATRIX_COLUMNS order. */
  cells: string[];
  /** Per cell: written by the researcher, filled by AI from the PDF or the abstract, or drafted from the abstract. */
  origin: CellOrigin[];
  /** For "pdf" cells: the sentence of the PDF they rest on, with its page. */
  sources: ({ page: number; quote: string } | null)[];
}

export interface MatrixPage {
  total: number;
  rows: MatrixRow[];
}

export const literatureMatrix = (query: string, offset: number, limit: number) =>
  call<MatrixPage>("literature_matrix", { query, offset, limit });
export const saveMatrixCell = (paperId: number, column: MatrixColumn, text: string) =>
  call<void>("save_matrix_cell", { paperId, column, text });
export const exportMatrix = () => call<{ file: string; count: number } | null>("export_matrix");
export const matrixAiPending = () => call<number>("matrix_ai_pending");
export const aiFillMatrix = () => call<{ suggested: number; remaining: number; error: string | null }>("ai_fill_matrix");
