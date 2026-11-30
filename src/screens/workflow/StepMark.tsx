import { useState } from "react";
import { t } from "../../i18n";
import { call, isDesktop } from "../../lib/api";
import type { StepMark as Mark } from "../../lib/workflow";

interface Props {
  step: number;
  mark: Mark | undefined;
  onSaved: (m: Mark) => void;
}

/** Marks a step done by hand and keeps a short note; the counted state shows when unmarked. */
export function StepMark({ step, mark, onSaved }: Props) {
  const [editing, setEditing] = useState(false);
  const [note, setNote] = useState(mark?.note ?? "");
  const [error, setError] = useState<string | null>(null);
  const done = mark?.done ?? false;

  const save = async (nextDone: boolean, nextNote: string) => {
    setError(null);
    try {
      if (isDesktop()) await call<void>("set_workflow_mark", { step, done: nextDone, note: nextNote });
      onSaved({ step, done: nextDone, note: nextNote.trim() });
      setEditing(false);
    } catch (e) {
      setError(e instanceof Error ? e.message : String(e));
    }
  };

  return (
    <div className="wf-mark">
      {mark?.note && !editing ? <p className="wf-note">{mark.note}</p> : null}
      {editing ? (
        <div className="wf-note-edit">
          <input className="input" maxLength={300} value={note} autoFocus placeholder={t("mis. skrining selesai 12 Des, tunggu masukan pembimbing")}
            aria-label={t("Catatan langkah")} onChange={(e) => setNote(e.target.value)} onKeyDown={(e) => e.key === "Enter" && void save(done, note)} />
          <button type="button" className="btn btn-primary" onClick={() => void save(done, note)}>{t("Simpan")}</button>
          <button type="button" className="btn" onClick={() => (setEditing(false), setNote(mark?.note ?? ""))}>{t("Batal")}</button>
        </div>
      ) : (
        <div className="wf-mark-actions">
          <button type="button" className="btn" aria-pressed={done} onClick={() => void save(!done, mark?.note ?? "")}>
            {done ? t("Kembalikan ke status otomatis") : t("Tandai selesai")}
          </button>
          <button type="button" className="btn" onClick={() => setEditing(true)}>{mark?.note ? t("Ubah catatan") : t("Tambah catatan")}</button>
        </div>
      )}
      {error ? <span className="refs-error" role="alert">{error}</span> : null}
    </div>
  );
}
