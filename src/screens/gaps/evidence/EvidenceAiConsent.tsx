import { t } from "../../../i18n";
import type { EvidenceAiPreview } from "../../../lib/apiEvidenceAi";
import { formatInt } from "../../../lib/format";
import { PdfAiCost } from "../../collection/PdfAiCost";

/** What leaves the computer and to whom, before anything is sent. */
export function EvidenceAiConsent({ preview, onSend, onCancel }: { preview: EvidenceAiPreview; onSend: () => void; onCancel: () => void }) {
  const { label, papers, waiting, withoutAbstract, words, costUsd } = preview;
  const later = waiting - papers.length;
  return (
    <div className="notice pdf-ai-consent" role="alertdialog" aria-label={t("Kirim abstrak ke AI")}>
      <strong>{t("Kirim {n} judul dan abstrak ke {ai}?", { n: formatInt(papers.length), ai: label })}</strong>
      <span>{t("Sekitar {words} kata, beserta nama kategori dan istilah kedua aspek.", { words: formatInt(words) })}</span>
      <PdfAiCost label={label} usd={costUsd} />
      {later > 0 ? <span>{t("Dokumen yang paling banyak disitasi dibaca lebih dulu. {n} dokumen lain menunggu giliran berikutnya.", { n: formatInt(later) })}</span> : null}
      {withoutAbstract > 0 ? <span>{t("{n} dokumen tanpa abstrak tidak dikirim.", { n: formatInt(withoutAbstract) })}</span> : null}
      <span>{t("Pemakaian ditagihkan pada kunci API Anda. AI dapat keliru, jadi periksa hasilnya melalui kutipan pada setiap dokumen.")}</span>
      <div className="pdf-ai-actions">
        <button type="button" className="btn btn-primary" onClick={onSend}>{t("Kirim dan baca")}</button>
        <button type="button" className="btn" onClick={onCancel}>{t("Batal")}</button>
      </div>
    </div>
  );
}
