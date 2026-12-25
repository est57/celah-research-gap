// Attaching many PDFs at once. The state lives outside the components, so the work goes on
// while the researcher looks at another screen.
import { t } from "../i18n";
import { isDesktop } from "./api";
import { attachPdfText, matchPdfText, type PdfAiOutcome, type PdfCandidate, type PdfMatch } from "./apiPdf";
import { emitDataChanged } from "./dataEvents";

export const MAX_FILES = 300;

export interface BatchItem {
  key: number;
  file: string;
  status: PdfMatch["status"] | "failed";
  candidates: PdfCandidate[];
  quotes: number;
  error: string | null;
  /** Kept in memory while there is a document to choose or AI may still read it. */
  pages: string[] | null;
  /** Ticked for reading with AI. */
  pick: boolean;
  ai: { status: "reading" | "done" | "failed"; outcome: PdfAiOutcome | null; error: string | null } | null;
}

export interface BatchState {
  /** The file being read, from 1; null when idle. */
  running: { n: number; total: number; file: string } | null;
  items: BatchItem[];
  error: string | null;
}

const EMPTY: BatchState = { running: null, items: [], error: null };
let state = EMPTY;
let run = 0;
let stopping = false;
let nextKey = 0;
const listeners = new Set<() => void>();

export const pdfBatch = () => state;

export function onPdfBatch(fn: () => void): () => void {
  listeners.add(fn);
  return () => listeners.delete(fn);
}

function set(change: Partial<BatchState>) {
  state = { ...state, ...change };
  listeners.forEach((fn) => fn());
}

const message = (e: unknown) => (e instanceof Error ? e.message : String(e));
export const patchItem = (key: number, change: Partial<BatchItem>) => set({ items: state.items.map((i) => (i.key === key ? { ...i, ...change } : i)) });

/** The researcher still has to decide about this file. */
export const isOpen = (i: BatchItem) => i.status === "unsure" || i.status === "exists";
/** A document keeps one PDF, so an earlier file of the list for it is not read any more. */
const replaced = (items: BatchItem[], id: number | undefined) => items.map((i) => (i.status === "attached" && i.candidates[0]?.id === id ? { ...i, pages: null } : i));

/** Forgets the list and stops reading; also used when another project is opened. */
export function clearPdfBatch() {
  run++;
  set(EMPTY);
}

/** Stops once the file being read is done, so its result is still listed. */
export function stopPdfBatch() {
  stopping = true;
}

export function showPdfBatchSample(items: BatchItem[]) {
  if (!state.items.length) set({ items });
}

/** Reads the files one after another; a file that cannot be read does not stop the rest. */
export async function startPdfBatch(files: File[]): Promise<void> {
  if (!files.length || state.running) return;
  if (files.length > MAX_FILES) return set({ error: t("Pilih paling banyak {n} PDF sekaligus.", { n: MAX_FILES }) });
  if (!isDesktop()) return set({ error: t("PDF hanya dapat dilampirkan di aplikasi desktop.") });
  const id = ++run;
  stopping = false;
  // Files still waiting for a decision stay in the list.
  set({ ...EMPTY, items: state.items.filter(isOpen) });
  const { readPdf } = await import("./pdfRead");
  for (const [i, file] of files.entries()) {
    if (run !== id) return;
    if (stopping) break;
    set({ running: { n: i + 1, total: files.length, file: file.name } });
    const item: BatchItem = { key: nextKey++, file: file.name, status: "failed", candidates: [], quotes: 0, error: null, pages: null, pick: false, ai: null };
    try {
      const pages = await readPdf(file, () => undefined);
      if (run !== id) return;
      const found = await matchPdfText(file.name, pages);
      Object.assign(item, found, { pages: found.status === "none" ? null : pages, pick: found.status === "attached" && !found.candidates[0]?.aiRead });
    } catch (err) {
      item.error = message(err);
    }
    if (run !== id) return;
    const before = item.status === "attached" ? replaced(state.items, item.candidates[0]?.id) : state.items;
    set({ items: [...before, item] });
  }
  set({ running: null });
  if (state.items.some((i) => i.status === "attached")) emitDataChanged();
}

/** Attaches a file to the document the researcher chose, replacing a PDF it already has. */
export async function choosePdfDocument(item: BatchItem, id: number): Promise<void> {
  const target = item.candidates.find((c) => c.id === id);
  if (!item.pages || !target) return;
  try {
    const info = await attachPdfText(id, target.title, item.file, item.pages);
    set({ items: replaced(state.items, id) });
    patchItem(item.key, { status: "attached", candidates: item.candidates.filter((c) => c.id === id), quotes: info?.quotes.length ?? 0, error: null, pick: !info?.ai });
    emitDataChanged();
  } catch (err) {
    patchItem(item.key, { error: message(err) });
  }
}

export function skipPdf(key: number) {
  set({ items: state.items.filter((i) => i.key !== key) });
}
