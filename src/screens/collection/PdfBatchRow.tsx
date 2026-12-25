import { useState } from "react";
import { t } from "../../i18n";
import type { PdfCandidate } from "../../lib/apiPdf";
import { formatInt } from "../../lib/format";
import { canRead } from "../../lib/pdfAiBatch";
import { choosePdfDocument, isOpen, patchItem, skipPdf, type BatchItem } from "../../lib/pdfBatch";
import { PdfAiResult } from "./PdfAiResult";

const label = (status: BatchItem["status"]) => {
  switch (status) {
    case "attached": return t("Terlampir");
    case "exists": return t("Sudah ada");
    case "unsure": return t("Meragukan");
    case "none": return t("Tidak ditemukan");
    case "failed": return t("Gagal");
  }
};

const name = (c: PdfCandidate) => (c.year ? `${c.title} (${c.year})` : c.title);

/** One file of the batch: where it went, or the choice left to the researcher. */
export function PdfBatchRow({ item, locked }: { item: BatchItem; locked: boolean }) {
  const [chosen, setChosen] = useState(item.candidates[0]?.id ?? 0);
  const [busy, setBusy] = useState(false);
  const target = item.candidates.find((c) => c.id === chosen);
  const open = isOpen(item);

  const attach = async () => {
    setBusy(true);
    await choosePdfDocument(item, chosen);
    setBusy(false);
  };

  return (
    <li>
      <span className="pdf-batch-badge" data-status={item.status}>{label(item.status)}</span>
      <div className="pdf-batch-body">
        {canRead(item) ? (
          <label className="pdf-batch-pick">
            <input type="checkbox" checked={item.pick} disabled={locked} onChange={(e) => patchItem(item.key, { pick: e.target.checked })} />
            <span className="pdf-batch-file">{item.file}</span>
          </label>
        ) : <span className="pdf-batch-file">{item.file}</span>}
        {item.status === "attached" ? (
          <span className="muted">{t("{title}: {n} kutipan", { title: item.candidates[0] ? name(item.candidates[0]) : "-", n: formatInt(item.quotes) })}</span>
        ) : null}
        {canRead(item) && !item.ai && item.candidates[0]?.aiRead ? <span className="muted">{t("PDF dokumen ini sudah pernah dibaca AI.")}</span> : null}
        {item.ai?.status === "reading" ? <span className="muted">{t("AI sedang membaca artikel ini. Prosesnya dapat memerlukan beberapa menit.")}</span> : null}
        {item.ai?.outcome ? <PdfAiResult outcome={item.ai.outcome} /> : null}
        {item.ai?.error ? <span className="refs-error" role="alert">{item.ai.error}</span> : null}
        {item.status === "exists" && target ? <span className="muted">{t("{title} sudah memiliki PDF.", { title: name(target) })}</span> : null}
        {item.status === "none" ? <span className="muted">{t("Tidak ada dokumen yang cocok. Bila artikelnya ada di koleksi, lampirkan dari rincian dokumennya.")}</span> : null}
        {item.status === "unsure" ? (
          <select className="input" aria-label={t("Dokumen untuk {file}", { file: item.file })} title={target ? name(target) : undefined} value={chosen} disabled={busy || locked} onChange={(e) => setChosen(Number(e.target.value))}>
            {item.candidates.map((c) => <option key={c.id} value={c.id}>{c.hasPdf ? t("{title}, sudah memiliki PDF", { title: name(c) }) : name(c)}</option>)}
          </select>
        ) : null}
        {item.error ? <span className="refs-error" role="alert">{item.error}</span> : null}
      </div>
      {open ? (
        <div className="pdf-batch-actions">
          <button type="button" className="btn" disabled={busy || locked || !target} onClick={() => void attach()}>{target?.hasPdf ? t("Ganti PDF") : t("Lampirkan")}</button>
          <button type="button" className="btn" disabled={busy || locked} onClick={() => skipPdf(item.key)}>{t("Lewati")}</button>
        </div>
      ) : null}
    </li>
  );
}
