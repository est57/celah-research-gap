import { t } from "../../i18n";
import type { PdfAiOutcome } from "../../lib/apiPdf";
import { formatInt } from "../../lib/format";

/** What a reading changed in the matrix. */
export function PdfAiResult({ outcome }: { outcome: PdfAiOutcome }) {
  const { filled, kept, dropped } = outcome;
  return (
    <span className="muted" role="status">
      {t("{n} sel matriks diisi.", { n: formatInt(filled) })}
      {kept ? ` ${t("{n} sel yang Anda tulis tidak diubah.", { n: formatInt(kept) })}` : null}
      {dropped ? ` ${t("{n} jawaban dibuang karena kutipannya tidak ditemukan di PDF.", { n: formatInt(dropped) })}` : null}
    </span>
  );
}
