import { useSyncExternalStore } from "react";
import { t } from "../../i18n";
import { formatInt } from "../../lib/format";
import { canRead, chosen, clearPdfAiBatch, onPdfAiBatch, pdfAiBatch, planPdfAiBatch, startPdfAiBatch, stopPdfAiBatch, type BatchPlan } from "../../lib/pdfAiBatch";
import { onPdfAi, pdfAiRun } from "../../lib/pdfAiRun";
import type { BatchItem } from "../../lib/pdfBatch";
import { PdfAiCost } from "./PdfAiCost";

const SHOWN = 5;

/** One consent for every article of the plan: what is sent, to whom and at what cost. */
function Consent({ plan }: { plan: BatchPlan }) {
  const { label, keys, pages, words, costUsd, doubtful } = plan;
  const more = doubtful.length - SHOWN;
  return (
    <div className="notice pdf-ai-consent" role="alertdialog" aria-label={t("Kirim teks PDF ke AI")}>
      <strong>{t("Kirim teks {n} PDF ke {ai}?", { n: formatInt(keys.length), ai: label })}</strong>
      <span>{t("Seluruhnya {pages} halaman, sekitar {words} kata. Daftar pustaka tidak dikirim.", { pages: formatInt(pages), words: formatInt(words) })}</span>
      <PdfAiCost label={label} usd={costUsd} />
      {doubtful.length ? (
        <span className="refs-error">
          {t("Judul dokumennya tidak ditemukan di halaman awal: {files}. Pastikan berkasnya benar.", { files: doubtful.slice(0, SHOWN).join("; ") + (more > 0 ? ` (+${formatInt(more)})` : "") })}
        </span>
      ) : null}
      <span>{t("Pemakaian ditagihkan pada kunci API Anda. Sebagian penerbit melarang pengiriman teks lengkap ke layanan AI, jadi periksa lisensi artikelnya. Jangan mengirim naskah yang bersifat rahasia.")}</span>
      <div className="pdf-ai-actions">
        <button type="button" className="btn btn-primary" onClick={() => void startPdfAiBatch()}>{t("Kirim dan baca")}</button>
        <button type="button" className="btn" onClick={clearPdfAiBatch}>{t("Batal")}</button>
      </div>
    </div>
  );
}

/** Reads the ticked PDFs of the list with AI, one after another. */
export function PdfBatchAi({ items, disabled }: { items: BatchItem[]; disabled: boolean }) {
  const { phase, plan, n, total, file, error } = useSyncExternalStore(onPdfAiBatch, pdfAiBatch);
  const single = useSyncExternalStore(onPdfAi, pdfAiRun);
  const count = chosen(items).length;
  const vars = { n: formatInt(n), total: formatInt(total), file };
  return (
    <div className="pdf-batch-ai">
      {phase === "idle" && items.some(canRead) ? (
        <div className="file-import-row">
          <button type="button" className="btn" disabled={disabled || !count || single?.busy} onClick={() => void planPdfAiBatch()}>
            {t("Baca {n} PDF dengan AI", { n: formatInt(count) })}
          </button>
          <span className="muted">{t("Mengisi matriks literatur dari teks lengkap artikel yang dicentang. Jumlah kata dan perkiraan biaya ditampilkan sebelum ada yang dikirim.")}</span>
        </div>
      ) : null}
      {phase === "measuring" ? <span className="muted" role="status">{t("Menghitung PDF {n} dari {total}...", vars)}</span> : null}
      {phase === "ask" && plan ? <Consent plan={plan} /> : null}
      {phase === "running" || phase === "stopping" ? (
        <div className="pdf-batch-bar" role="status">
          <span className="pdf-batch-file">
            {phase === "stopping" ? t("Berhenti setelah artikel ini selesai: {file}", vars) : t("AI membaca artikel {n} dari {total}: {file}", vars)}
          </span>
          <button type="button" className="btn" disabled={phase === "stopping"} onClick={stopPdfAiBatch}>{t("Hentikan")}</button>
        </div>
      ) : null}
      {error ? <span className="refs-error" role="alert">{error}</span> : null}
    </div>
  );
}
