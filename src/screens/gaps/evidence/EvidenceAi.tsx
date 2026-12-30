import { useState } from "react";
import { t } from "../../../i18n";
import { isDesktop } from "../../../lib/api";
import type { EvidenceAxis, EvidenceMapData } from "../../../lib/apiEvidence";
import { clearEvidenceAi, evidenceAiFill, evidenceAiPreview, type EvidenceAiOutcome, type EvidenceAiPreview } from "../../../lib/apiEvidenceAi";
import { formatInt } from "../../../lib/format";
import { EvidenceAiConsent } from "./EvidenceAiConsent";

const sample = import.meta.env.DEV ? () => import("../../../dev/sampleEvidence") : null;

interface Props {
  map: EvidenceMapData;
  row: EvidenceAxis;
  col: EvidenceAxis;
  within: number | null;
  /** Documents were read or cleared, so the table is counted again. */
  onChanged: () => void;
  /** Lists the documents AI answered. */
  onReview: () => void;
}

type Step = { at: "idle" } | { at: "asking" } | { at: "ask"; preview: EvidenceAiPreview } | { at: "running"; count: number } | { at: "clear" };

function told(o: EvidenceAiOutcome): string {
  const n = formatInt;
  return [
    t("{n} dokumen dibaca AI. Pembacaan per aspek: {a} mendapat kategori, {b} di luar kategori yang ada, {c} tidak disebutkan.", { n: n(o.read), a: n(o.listed), b: n(o.other), c: n(o.none) }),
    o.rejected ? t("{n} pembacaan tidak dipakai karena kutipannya tidak ditemukan dalam teks. Dokumennya dapat Anda isi sendiri.", { n: n(o.rejected) }) : "",
    o.waiting ? t("{n} dokumen lain masih dapat dibaca AI.", { n: n(o.waiting) }) : "",
  ].filter(Boolean).join(" ");
}

/** Has AI read the documents the rules could not: first the cost, then up to 30 per run. */
export function EvidenceAi({ map, row, col, within, onChanged, onReview }: Props) {
  const [step, setStep] = useState<Step>({ at: "idle" });
  const [note, setNote] = useState<{ text: string; error: boolean } | null>(null);
  const unread = map.documents - map.both;
  const idle = () => setStep({ at: "idle" });
  const attempt = async (work: () => Promise<void>) => {
    setNote(null);
    try {
      await work();
    } catch (e) {
      setNote({ text: e instanceof Error ? e.message : String(e), error: true });
      idle();
    }
  };
  const ask = () => attempt(async () => {
    setStep({ at: "asking" });
    const preview = isDesktop() ? await evidenceAiPreview(row.id, col.id, within) : (await sample?.())?.SAMPLE_AI;
    if (preview?.papers.length) return setStep({ at: "ask", preview });
    setNote({ text: t("Semua dokumen yang memiliki abstrak sudah dibaca. Sisanya dapat Anda isi sendiri."), error: false });
    idle();
  });
  const send = (preview: EvidenceAiPreview) => attempt(async () => {
    if (!isDesktop()) return idle();
    setStep({ at: "running", count: preview.papers.length });
    const o = await evidenceAiFill(row.id, col.id, within, preview);
    setNote({ text: [o.read || !o.error ? told(o) : "", o.error].filter(Boolean).join(" "), error: o.error !== null });
    idle();
    if (o.read) onChanged();
  });
  const clear = () => attempt(async () => {
    if (isDesktop()) await clearEvidenceAi([row.id, col.id]);
    idle();
    onChanged();
  });
  const filled = row.ai + col.ai > 0;
  if (!unread && !filled && !note) return null;
  return (
    <div className="ev-ai">
      {step.at === "ask" ? <EvidenceAiConsent preview={step.preview} onSend={() => void send(step.preview)} onCancel={idle} /> : null}
      {step.at === "running" ? <span role="status">{t("AI sedang membaca {n} dokumen...", { n: formatInt(step.count) })}</span> : null}
      {step.at === "clear" ? (
        <div className="ev-actions" role="alertdialog" aria-label={t("Hapus isian AI")}>
          <span>{t("Hapus semua isian AI pada aspek {a} dan {b}? Isian Anda sendiri tetap ada.", { a: row.name, b: col.name })}</span>
          <button type="button" className="btn btn-danger" onClick={() => void clear()}>{t("Hapus isian AI")}</button>
          <button type="button" className="btn" onClick={idle}>{t("Batal")}</button>
        </div>
      ) : null}
      {step.at === "idle" || step.at === "asking" ? (
        <div className="ev-actions">
          {unread ? <button type="button" className="btn" disabled={step.at === "asking"} onClick={() => void ask()}>{step.at === "asking" ? t("Menghitung biaya...") : t("Lengkapi dengan AI")}</button> : null}
          {filled ? <button type="button" className="btn" onClick={onReview}>{t("Periksa isian AI")}</button> : null}
          {filled ? <button type="button" className="btn" onClick={() => { setNote(null); setStep({ at: "clear" }); }}>{t("Hapus isian AI")}</button> : null}
          <span className="muted">{t("AI membaca judul dan abstrak dokumen yang belum terbaca, dan setiap kategori disertai kutipannya. Perkiraan biaya ditampilkan sebelum ada yang dikirim.")}</span>
        </div>
      ) : null}
      {note ? <span className={note.error ? "refs-error" : "muted"} role={note.error ? "alert" : "status"}>{note.text}</span> : null}
    </div>
  );
}
