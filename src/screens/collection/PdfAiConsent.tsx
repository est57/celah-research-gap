import { t } from "../../i18n";
import type { PdfAiPreview } from "../../lib/apiPdf";
import { formatInt } from "../../lib/format";
import { PdfAiCost } from "./PdfAiCost";

interface Props {
  file: string;
  total: number;
  preview: PdfAiPreview;
  onSend: () => void;
  onCancel: () => void;
}

/** What leaves the computer and to whom, before anything is sent. */
export function PdfAiConsent({ file, total, preview, onSend, onCancel }: Props) {
  const { label, pages, words, costUsd, titleFound } = preview;
  return (
    <div className="notice pdf-ai-consent" role="alertdialog" aria-label={t("Kirim teks PDF ke AI")}>
      <strong>{t("Kirim teks PDF ke {ai}?", { ai: label })}</strong>
      <span>{t("{file}: halaman 1 sampai {n} dari {total}, sekitar {words} kata. Daftar pustaka tidak dikirim.", { file, n: pages, total, words: formatInt(words) })}</span>
      <PdfAiCost label={label} usd={costUsd} />
      {!titleFound ? <span className="refs-error">{t("Judul dokumen ini tidak ditemukan di halaman awal PDF. Pastikan berkasnya benar.")}</span> : null}
      <span>{t("Pemakaian ditagihkan pada kunci API Anda. Sebagian penerbit melarang pengiriman teks lengkap ke layanan AI, jadi periksa lisensi artikelnya. Jangan mengirim naskah yang bersifat rahasia.")}</span>
      <div className="pdf-ai-actions">
        <button type="button" className="btn btn-primary" onClick={onSend}>{t("Kirim dan baca")}</button>
        <button type="button" className="btn" onClick={onCancel}>{t("Batal")}</button>
      </div>
    </div>
  );
}
