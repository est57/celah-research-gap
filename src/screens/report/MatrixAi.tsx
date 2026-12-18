import { useEffect, useState } from "react";
import { isDesktop } from "../../lib/api";
import { aiFillMatrix, matrixAiPending } from "../../lib/apiMatrix";
import { formatInt } from "../../lib/format";
import { t } from "../../i18n";

/** Fills the matrix from abstracts with OpenAI, 30 documents per click, most cited first. */
export function MatrixAi({ onDone }: { onDone: () => void }) {
  const [pending, setPending] = useState<number | null>(null);
  const [busy, setBusy] = useState(false);
  const [note, setNote] = useState<{ text: string; error: boolean } | null>(null);
  const desktop = isDesktop();
  useEffect(() => {
    if (desktop) matrixAiPending().then(setPending).catch(() => undefined);
  }, [desktop]);

  const run = async () => {
    setBusy(true);
    setNote(null);
    try {
      const r = await aiFillMatrix();
      setPending(r.remaining);
      setNote(r.error ? { text: r.error, error: true } : { text: t("{n} dokumen berhasil diisi AI. {left} dokumen lainnya belum diproses.", { n: formatInt(r.suggested), left: formatInt(r.remaining) }), error: false });
      if (r.suggested > 0) onDone();
    } catch (e) {
      setNote({ text: e instanceof Error ? e.message : String(e), error: true });
    } finally {
      setBusy(false);
    }
  };
  return (
    <div className="matrix-ai">
      <button type="button" className="btn btn-primary" disabled={!desktop || busy || pending === 0} onClick={() => void run()}
        title={t("Abstrak dikirim ke penyedia AI memakai kunci API Anda")}>
        {busy ? t("AI sedang membaca abstrak...") : t("Isi dengan AI (30 dokumen berikutnya)")}
      </button>
      <span className="muted">{pending !== null ? t("{n} dokumen dengan abstrak belum diisi AI", { n: formatInt(pending) }) : t("Butuh kunci API penyedia AI di Pengaturan")}</span>
      {note ? <span className={note.error ? "refs-error" : "muted"} role="status">{note.text}</span> : null}
    </div>
  );
}
