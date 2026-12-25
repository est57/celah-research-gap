import { beforeEach, describe, expect, it, vi } from "vitest";
import type { PdfMatch } from "../apiPdf";

const api = vi.hoisted(() => ({ matchPdfText: vi.fn(), attachPdfText: vi.fn(), pdfAiPreview: vi.fn(), readPdfAi: vi.fn() }));
vi.mock("../api", () => ({ isDesktop: () => true }));
vi.mock("../apiPdf", () => api);
vi.mock("../pdfRead", () => ({ readPdf: async (f: File) => [`text of ${f.name}`] }));
vi.mock("../dataEvents", () => ({ emitDataChanged: () => undefined }));

import { chosen, clearPdfAiBatch, pdfAiBatch, planPdfAiBatch, startPdfAiBatch, stopPdfAiBatch } from "../pdfAiBatch";
import { clearPdfAi } from "../pdfAiRun";
import { choosePdfDocument, clearPdfBatch, pdfBatch, startPdfBatch } from "../pdfBatch";

const outcome = { info: null, filled: 5, kept: 0, dropped: 0 };
/** "3.pdf" belongs to document 3; "3r.pdf" was read before; "3x.pdf" is another file for it. */
const attach = (...names: string[]) => startPdfBatch(names.map((name) => ({ name }) as File));
const states = () => pdfBatch().items.map((i) => i.ai?.status ?? "-");

beforeEach(() => {
  clearPdfBatch();
  clearPdfAiBatch();
  clearPdfAi();
  vi.resetAllMocks();
  api.matchPdfText.mockImplementation(async (name: string): Promise<PdfMatch> => {
    const c = { id: parseInt(name, 10), title: name, year: null, hasPdf: false, aiRead: name.includes("r") };
    return { status: name.includes("x") ? "exists" : "attached", candidates: [c], quotes: 1 };
  });
  api.attachPdfText.mockResolvedValue({ quotes: [], ai: null });
  api.pdfAiPreview.mockResolvedValue({ provider: "openai", label: "OpenAI", pages: 10, words: 1000, costUsd: 0.04, titleFound: true });
  api.readPdfAi.mockResolvedValue(outcome);
});

describe("reading many PDFs with AI", () => {
  it("sends nothing before consent, then only what was measured", async () => {
    await attach("1.pdf", "2r.pdf", "3.pdf");
    await planPdfAiBatch();
    expect(pdfAiBatch()).toMatchObject({ phase: "ask", plan: { words: 2000, pages: 20, costUsd: 0.08 } });
    expect(api.readPdfAi).not.toHaveBeenCalled();
    await startPdfAiBatch();
    expect(api.readPdfAi.mock.calls.map((c) => [c[0], c[2]])).toEqual([[1, "openai"], [3, "openai"]]);
    expect(states()).toEqual(["done", "-", "done"]);
    expect(pdfAiBatch().phase).toBe("idle");
    await startPdfAiBatch();
    expect(api.readPdfAi).toHaveBeenCalledTimes(2);
  });

  it("stops after three failures in a row and keeps the rest for later", async () => {
    await attach("1.pdf", "2.pdf", "3.pdf", "4.pdf", "5.pdf");
    api.readPdfAi.mockResolvedValueOnce(outcome).mockRejectedValue(new Error("no"));
    await planPdfAiBatch();
    await startPdfAiBatch();
    expect(states()).toEqual(["done", "failed", "failed", "failed", "-"]);
    expect(pdfAiBatch().error).toBeTruthy();
    expect(chosen(pdfBatch().items)).toHaveLength(4);
  });

  it("finishes the article being read when stopped, and none when the project changes", async () => {
    await attach("1.pdf", "2.pdf");
    api.readPdfAi.mockImplementationOnce(async () => (stopPdfAiBatch(), outcome));
    await planPdfAiBatch();
    await startPdfAiBatch();
    expect(states()).toEqual(["done", "-"]);
    api.readPdfAi.mockImplementationOnce(async () => (clearPdfBatch(), clearPdfAiBatch(), clearPdfAi(), outcome));
    await attach("1.pdf", "2.pdf");
    await planPdfAiBatch();
    await startPdfAiBatch();
    expect(api.readPdfAi).toHaveBeenCalledTimes(2);
    expect(pdfBatch().items).toEqual([]);
  });

  it("reads only the file a document ended up with", async () => {
    await attach("1.pdf", "1x.pdf");
    await choosePdfDocument(pdfBatch().items[1], 1);
    // The title goes along, so the backend notices when the id names another document.
    expect(api.attachPdfText).toHaveBeenCalledWith(1, "1x.pdf", "1x.pdf", ["text of 1x.pdf"]);
    expect(chosen(pdfBatch().items).map((i) => i.file)).toEqual(["1x.pdf"]);
  });
});
