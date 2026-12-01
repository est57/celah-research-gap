import { useState } from "react";
import { isDesktop } from "../../lib/api";
import { topicReviewDraft, type ReviewDraft } from "../../lib/apiAi";
import { t } from "../../i18n";

/** Asks OpenAI for review paragraphs on one topic; citations point only to collection documents. */
export function TopicDraft({ k, topic, title }: { k: number; topic: number; title: string }) {
  const [draft, setDraft] = useState<ReviewDraft | null>(null);
  const [busy, setBusy] = useState(false);
  const [note, setNote] = useState<string | null>(null);

  const run = async () => {
    setBusy(true);
    setNote(null);
    setDraft(null);
    try {
      setDraft(await topicReviewDraft(k, topic, title));
      setNote(t("Draf disimpan dan dapat diekspor sebagai Bab 2 di Laporan & ekspor."));
    } catch (e) {
      setNote(e instanceof Error ? e.message : String(e));
    } finally {
      setBusy(false);
    }
  };
  const copy = async () => {
    if (!draft) return;
    const text = `${draft.paragraphs.join("\n\n")}\n\n${t("Daftar pustaka")}\n${draft.references.join("\n")}`;
    try {
      await navigator.clipboard.writeText(text);
      setNote(t("Tersalin"));
    } catch {
      setNote(t("Gagal menyalin; pilih teks lalu salin manual."));
    }
  };
  return (
    <div className="topic-draft">
      <div className="topic-draft-bar">
        <button type="button" className="btn" disabled={!isDesktop() || busy} onClick={() => void run()}>
          {busy ? t("Menyusun draf...") : draft ? t("Susun ulang") : t("Susun draf tinjauan pustaka")}
        </button>
        {draft ? <button type="button" className="btn" onClick={() => void copy()}>{t("Salin")}</button> : null}
        {note ? <span className="muted" role="status">{note}</span> : null}
      </div>
      {draft ? (
        <div className="topic-draft-text">
          {draft.paragraphs.map((p, i) => <p key={i}>{p}</p>)}
          {draft.references.length ? (
            <>
              <strong>{t("Daftar pustaka")}</strong>
              <ul>{draft.references.map((r) => <li key={r}>{r}</li>)}</ul>
            </>
          ) : null}
          <p className="muted">{t("Draf ini disusun AI hanya berdasarkan abstrak. Periksa setiap pernyataan dengan membaca dokumen aslinya sebelum digunakan.")}</p>
        </div>
      ) : null}
    </div>
  );
}
