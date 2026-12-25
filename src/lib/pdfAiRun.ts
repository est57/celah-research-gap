// Reading one article with AI. The state lives outside the components, so the reading goes
// on, and cannot be started twice, while the researcher looks at another document.
import type { AiProvider } from "./apiAi";
import { readPdfAi, type LoadedPdf, type PdfAiOutcome } from "./apiPdf";
import { emitDataChanged } from "./dataEvents";

export interface PdfAiRun {
  /** The document being read, or read last. */
  id: number;
  busy: boolean;
  outcome: PdfAiOutcome | null;
  error: string | null;
}

let run: PdfAiRun | null = null;
const listeners = new Set<() => void>();

export const pdfAiRun = () => run;

export function onPdfAi(fn: () => void): () => void {
  listeners.add(fn);
  return () => listeners.delete(fn);
}

function set(next: PdfAiRun | null) {
  run = next;
  listeners.forEach((fn) => fn());
}

/** Forgets the last reading; also used when another project is opened. */
export function clearPdfAi() {
  set(null);
}

/** The finished reading, or null when another one is going on or this one was forgotten. */
export async function startPdfAi(id: number, pdf: LoadedPdf, provider: AiProvider): Promise<PdfAiRun | null> {
  if (run?.busy) return null;
  const mine: PdfAiRun = { id, busy: true, outcome: null, error: null };
  set(mine);
  let next: PdfAiRun;
  try {
    next = { ...mine, busy: false, outcome: await readPdfAi(id, pdf, provider) };
  } catch (e) {
    next = { ...mine, busy: false, error: e instanceof Error ? e.message : String(e) };
  }
  if (run !== mine) return null;
  set(next);
  if (next.outcome) emitDataChanged();
  return next;
}
