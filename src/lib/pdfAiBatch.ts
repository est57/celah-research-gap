// Reading many attached PDFs with AI after one consent. Works through the list of
// pdfBatch, one article at a time, so what is done stays when the rest is stopped.
import { t } from "../i18n";
import { isDesktop } from "./api";
import type { AiProvider } from "./apiAi";
import { pdfAiPreview, type PdfAiPreview } from "./apiPdf";
import { pdfAiRun, startPdfAi } from "./pdfAiRun";
import { patchItem, pdfBatch, type BatchItem } from "./pdfBatch";

/** Failures in a row after which the rest is not sent; usually the key or the network. */
const MAX_FAILED = 3;

export interface BatchPlan {
  provider: AiProvider;
  label: string;
  keys: number[];
  pages: number;
  words: number;
  costUsd: number;
  /** Files whose first pages do not show the title of their document. */
  doubtful: string[];
}

export interface AiBatchState {
  phase: "idle" | "measuring" | "ask" | "running" | "stopping";
  plan: BatchPlan | null;
  /** The article being measured or read, from 1. */
  n: number;
  total: number;
  file: string;
  error: string | null;
}

const EMPTY: AiBatchState = { phase: "idle", plan: null, n: 0, total: 0, file: "", error: null };
let state = EMPTY;
let run = 0;
const listeners = new Set<() => void>();

export const pdfAiBatch = () => state;

export function onPdfAiBatch(fn: () => void): () => void {
  listeners.add(fn);
  return () => listeners.delete(fn);
}

function set(change: Partial<AiBatchState>) {
  state = { ...state, ...change };
  listeners.forEach((fn) => fn());
}

const message = (e: unknown) => (e instanceof Error ? e.message : String(e));

/** Attached, with its text at hand, and not read in this list yet. */
export const canRead = (i: BatchItem) => i.status === "attached" && i.pages !== null && i.candidates.length > 0 && i.ai?.status !== "done";
export const chosen = (items: BatchItem[]) => items.filter((i) => canRead(i) && i.pick);

/** Forgets the question and sends nothing more; also used when another project is opened. */
export function clearPdfAiBatch() {
  run++;
  set(EMPTY);
}

/** Stops once the article being read is done, so what was paid for is kept. */
export function stopPdfAiBatch() {
  if (state.phase === "running") set({ phase: "stopping" });
}

const samplePreview = async (): Promise<PdfAiPreview | null> => (import.meta.env.DEV ? (await import("../dev/samplePdf")).SAMPLE_PREVIEW : null);

/** Adds up what the chosen articles would send. Sends nothing. */
export async function planPdfAiBatch(): Promise<void> {
  const items = chosen(pdfBatch().items);
  if (!items.length || state.phase !== "idle") return;
  const id = ++run;
  set({ ...EMPTY, phase: "measuring", total: items.length });
  let plan: BatchPlan | null = null;
  try {
    for (const [i, item] of items.entries()) {
      set({ n: i + 1, file: item.file });
      const p = isDesktop() ? await pdfAiPreview(item.candidates[0].id, item.pages ?? []) : await samplePreview();
      if (run !== id) return;
      if (!p) return set(EMPTY);
      if (plan && plan.provider !== p.provider) throw new Error(t("Penyedia AI diganti saat penghitungan; ulangi."));
      plan ??= { provider: p.provider, label: p.label, keys: [], pages: 0, words: 0, costUsd: 0, doubtful: [] };
      plan.keys.push(item.key);
      plan.pages += p.pages;
      plan.words += p.words;
      plan.costUsd += p.costUsd;
      if (!p.titleFound) plan.doubtful.push(item.file);
    }
    set({ phase: "ask", plan });
  } catch (e) {
    if (run === id) set({ ...EMPTY, error: message(e) });
  }
}

/** Sends the articles of the plan the researcher agreed to, and only those. */
export async function startPdfAiBatch(): Promise<void> {
  const { plan, phase } = state;
  if (!plan || phase !== "ask") return;
  if (!isDesktop()) return set({ ...EMPTY, error: t("Pratinjau browser: AI hanya dapat dipakai di aplikasi desktop.") });
  if (pdfAiRun()?.busy) return set({ error: t("AI sedang membaca artikel lain.") });
  const id = ++run;
  let failed = 0;
  let error: string | null = null;
  set({ phase: "running", total: plan.keys.length, error: null });
  for (const [i, key] of plan.keys.entries()) {
    if (state.phase === "stopping") break;
    const item = pdfBatch().items.find((x) => x.key === key);
    if (!item?.pages) continue;
    set({ n: i + 1, file: item.file });
    patchItem(key, { ai: { status: "reading", outcome: null, error: null } });
    const result = await startPdfAi(item.candidates[0].id, { name: item.file, pages: item.pages }, plan.provider);
    if (run !== id) return;
    if (result?.outcome) {
      failed = 0;
      // The text is not needed any more.
      patchItem(key, { ai: { status: "done", outcome: result.outcome, error: null }, pages: null });
      continue;
    }
    patchItem(key, { ai: { status: "failed", outcome: null, error: result?.error ?? t("Pembacaan tidak selesai.") } });
    if (++failed === MAX_FAILED && i + 1 < plan.keys.length) {
      error = t("Pembacaan dihentikan karena {n} artikel berturut-turut gagal. Artikel sisanya tidak dikirim.", { n: MAX_FAILED });
      break;
    }
  }
  set({ ...EMPTY, error });
}
