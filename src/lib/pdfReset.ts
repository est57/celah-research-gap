import { clearPdfAiBatch } from "./pdfAiBatch";
import { clearPdfAi } from "./pdfAiRun";
import { clearPdfBatch } from "./pdfBatch";

/** Drops everything about PDFs that is tied to document ids. Call when another project was
 * opened or a backup restored, since the same ids then name other documents. */
export function forgetPdfWork() {
  clearPdfBatch();
  clearPdfAiBatch();
  clearPdfAi();
}
