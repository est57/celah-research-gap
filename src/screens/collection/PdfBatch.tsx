import { useEffect, useRef, useSyncExternalStore, type ChangeEvent } from "react";
import { t } from "../../i18n";
import { isDesktop } from "../../lib/api";
import { formatInt } from "../../lib/format";
import { onPdfAiBatch, pdfAiBatch } from "../../lib/pdfAiBatch";
import { clearPdfBatch, onPdfBatch, pdfBatch, showPdfBatchSample, startPdfBatch, stopPdfBatch, type BatchItem } from "../../lib/pdfBatch";
import { PdfBatchAi } from "./PdfBatchAi";
import { PdfBatchRow } from "./PdfBatchRow";

// What needs a decision comes first.
const ORDER: BatchItem["status"][] = ["unsure", "exists", "none", "failed", "attached"];

/** Attaches many PDFs at once and lists which document each one was matched to. */
export function PdfBatch() {
  const { running, items, error } = useSyncExternalStore(onPdfBatch, pdfBatch);
  // While AI reads, or waits for consent, the list stays as it was measured.
  const locked = useSyncExternalStore(onPdfAiBatch, pdfAiBatch).phase !== "idle";
  const input = useRef<HTMLInputElement>(null);
  useEffect(() => {
    if (import.meta.env.DEV && !isDesktop()) void import("../../dev/samplePdfBatch").then((m) => showPdfBatchSample(m.SAMPLE_PDF_BATCH));
  }, []);

  const pick = (e: ChangeEvent<HTMLInputElement>) => {
    const files = [...(e.target.files ?? [])];
    // Cleared so the same files can be chosen again.
    e.target.value = "";
    void startPdfBatch(files);
  };
  const count = (...of: BatchItem["status"][]) => formatInt(items.filter((i) => of.includes(i.status)).length);
  const sorted = [...items].sort((a, b) => ORDER.indexOf(a.status) - ORDER.indexOf(b.status) || a.key - b.key);

  return (
    <div className="file-import">
      <div className="file-import-row">
        <input ref={input} type="file" accept="application/pdf,.pdf" multiple hidden onChange={pick} />
        <button type="button" className="btn" disabled={running !== null || locked} onClick={() => input.current?.click()}>{t("Lampirkan banyak PDF")}</button>
        <span className="muted">{t("Celah mencocokkan tiap PDF dengan dokumen di koleksi melalui judul dan DOI. PDF dibaca di komputer ini; hanya kutipannya yang disimpan.")}</span>
      </div>
      {error ? <span className="message" data-kind="error" role="alert">{error}</span> : null}
      {running ? (
        <div className="pdf-batch-bar" role="status">
          <span className="pdf-batch-file">{t("Membaca PDF {n} dari {total}: {file}", { n: formatInt(running.n), total: formatInt(running.total), file: running.file })}</span>
          <button type="button" className="btn" onClick={stopPdfBatch}>{t("Hentikan")}</button>
        </div>
      ) : null}
      {items.length ? (
        <section className="pdf-batch" aria-label={t("Hasil pencocokan PDF")}>
          <div className="pdf-batch-bar">
            <strong className="pdf-batch-file">
              {t("{a} terlampir, {b} perlu keputusan, {c} tidak ditemukan, {d} gagal dibaca", { a: count("attached"), b: count("unsure", "exists"), c: count("none"), d: count("failed") })}
            </strong>
            {running || locked ? null : <button type="button" className="btn" onClick={clearPdfBatch}>{t("Tutup")}</button>}
          </div>
          <PdfBatchAi items={items} disabled={running !== null} />
          <ul>{sorted.map((i) => <PdfBatchRow key={i.key} item={i} locked={locked} />)}</ul>
        </section>
      ) : null}
    </div>
  );
}
