import { useEffect, useState } from "react";
import { isDesktop } from "../../lib/api";
import { deleteReviewDraft, exportChapter, listReviewDrafts, type SavedDraft } from "../../lib/apiAi";
import { formatInt } from "../../lib/format";
import { t } from "../../i18n";
import { DraftCard } from "./DraftCard";

const sample = import.meta.env.DEV ? () => import("../../dev/sampleDrafts").then((m) => m.SAMPLE_DRAFTS) : null;

/** Chapter 2 in Word: the saved topic drafts, their references and the literature matrix. */
export function ChapterView() {
  const [drafts, setDrafts] = useState<SavedDraft[] | null>(null);
  const [note, setNote] = useState<{ text: string; error: boolean } | null>(null);
  const [busy, setBusy] = useState(false);
  const desktop = isDesktop();

  useEffect(() => {
    (desktop ? listReviewDrafts() : (sample?.() ?? Promise.resolve([]))).then(setDrafts).catch(() => setDrafts([]));
  }, [desktop]);

  const save = async () => {
    setBusy(true);
    setNote(null);
    try {
      const r = await exportChapter();
      setNote(r ? { text: t("Tersimpan sebagai {name}", { name: r.file }), error: false } : null);
    } catch (e) {
      setNote({ text: e instanceof Error ? e.message : String(e), error: true });
    } finally {
      setBusy(false);
    }
  };
  const remove = async (id: number) => {
    if (desktop) await deleteReviewDraft(id).catch(() => false);
    setDrafts((all) => (all ?? []).filter((d) => d.id !== id));
  };

  return (
    <div className="matrix-screen">
      <div className="matrix-bar">
        <span className="muted">{t("{n} draf topik tersimpan", { n: formatInt(drafts?.length ?? 0) })}</span>
        <button type="button" className="btn btn-primary" disabled={!desktop || busy} onClick={() => void save()}>
          {busy ? t("Menyusun dokumen...") : t("Ekspor Bab 2 (Word)")}
        </button>
      </div>
      <p className="muted matrix-intro">
        {t("Dokumen Word ini berisi draf tinjauan pustaka per topik (disusun di Konseptual > Topik semantik), daftar pustaka gabungan, dan lampiran matriks literatur berorientasi lanskap dari sel yang diisi Anda atau AI. Untuk mengganti draf sebuah topik, susun ulang draf tersebut.")}
      </p>
      {!desktop ? <div className="notice">{t("Pratinjau browser: angka di halaman ini adalah data contoh.")}</div> : null}
      {note ? <p className={note.error ? "refs-error" : "muted"} role="status">{note.text}</p> : null}
      {drafts && drafts.length === 0 ? <p className="muted">{t("Belum ada draf. Buka Konseptual > Topik semantik, lalu klik Susun draf tinjauan pustaka pada topik yang relevan.")}</p> : null}
      <div className="sem-list">
        {(drafts ?? []).map((d) => <DraftCard key={d.id} draft={d} onDelete={() => void remove(d.id)} />)}
      </div>
    </div>
  );
}
