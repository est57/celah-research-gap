import { t } from "../../i18n";
import { MATRIX_LABEL } from "../../lib/apiMatrix";
import type { PdfInfo } from "../../lib/apiPdf";
import { numbersNotIn } from "../../lib/quoteNumbers";

/** What was read from the PDF: answers by AI with their quote, then the quotes found. */
export function PdfFindings({ info }: { info: PdfInfo }) {
  return (
    <>
      {info.ai ? (
        <>
          <span className="muted">{t("Dibaca {model}. Bandingkan setiap isian dengan kutipannya sebelum dipakai.", { model: info.ai.model })}</span>
          {info.ai.cells.length ? (
            <ul className="pdf-quotes pdf-answers">
              {info.ai.cells.map((c) => {
                const loose = numbersNotIn(c.text, c.quote);
                return <li key={c.col}>
                  <span className="muted">{t(MATRIX_LABEL[c.col])} · {t("hlm. PDF {n}", { n: c.page })}</span>
                  <span>{c.text}</span>
                  <q className="muted">{c.quote}</q>
                  {loose.length ? <span className="pdf-loose">{t("Angka {n} tidak ada dalam kutipan ini; periksa di artikelnya.", { n: loose.join("; ") })}</span> : null}
                </li>;
              })}
            </ul>
          ) : <span className="muted">{t("AI tidak menemukan isian yang didukung kutipan dari artikel ini.")}</span>}
        </>
      ) : null}
      {info.quotes.length ? (
        <ul className="pdf-quotes">
          {info.quotes.map((q, i) => (
            <li key={i}>
              <span className="muted">
                {q.kind === "gap" ? t("Saran penelitian") : t("Keterbatasan")} · {t("hlm. PDF {n}", { n: q.page })}
                {q.source === "ai" ? ` · ${t("ditemukan AI")}` : null}
              </span>
              <q>{q.text}</q>
            </li>
          ))}
        </ul>
      ) : <span className="muted">{t("Tidak ditemukan kalimat tentang keterbatasan atau saran penelitian lanjutan.")}</span>}
    </>
  );
}
