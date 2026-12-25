import workerUrl from "pdfjs-dist/legacy/build/pdf.worker.min.mjs?url";
import { t } from "../i18n";
import { pageText, type TextRun } from "./pdfLines";

const MAX_BYTES = 80 * 1024 * 1024;
const MAX_PAGES = 600;

function readable(err: unknown): string {
  const name = err instanceof Error ? err.name : "";
  if (name === "PasswordException") return t("PDF ini dilindungi kata sandi dan tidak dapat dibaca.");
  return t("PDF ini tidak dapat dibaca; berkasnya mungkin rusak.");
}

/** The text of every page. The PDF is parsed in a worker, on this computer only. */
export async function readPdf(file: File, onPage: (page: number, total: number) => void): Promise<string[]> {
  if (file.size > MAX_BYTES) throw new Error(t("Ukuran PDF maksimal 80 MB."));
  // Loaded on first use, so the reader does not slow down the start of the app.
  const pdf = await import("pdfjs-dist/legacy/build/pdf.mjs");
  pdf.GlobalWorkerOptions.workerSrc = workerUrl;
  const task = pdf.getDocument({ data: new Uint8Array(await file.arrayBuffer()), verbosity: 0, disableFontFace: true });
  try {
    const doc = await task.promise;
    if (doc.numPages > MAX_PAGES) throw new RangeError();
    const pages: string[] = [];
    for (let n = 1; n <= doc.numPages; n++) {
      const page = await doc.getPage(n);
      const content = await page.getTextContent();
      pages.push(pageText(content.items.filter((i): i is typeof i & TextRun => "str" in i)));
      page.cleanup();
      onPage(n, doc.numPages);
    }
    return pages;
  } catch (err) {
    throw new Error(err instanceof RangeError ? t("PDF maksimal {n} halaman.", { n: MAX_PAGES }) : readable(err));
  } finally {
    await task.destroy();
  }
}
