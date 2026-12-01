import { useState } from "react";
import type { SavedDraft } from "../../lib/apiAi";
import { formatInt } from "../../lib/format";
import { t } from "../../i18n";

/** One saved topic draft: title, size, a preview on demand, and delete after confirming. */
export function DraftCard({ draft: d, onDelete }: { draft: SavedDraft; onDelete: () => void }) {
  const [open, setOpen] = useState(false);
  const [confirm, setConfirm] = useState(false);
  return (
    <article className="sem-card">
      <div className="sem-head">
        <strong>{d.title}</strong>
        <span className="muted num">{t("{p} paragraf · {r} pustaka", { p: formatInt(d.paragraphs.length), r: formatInt(d.references.length) })}</span>
      </div>
      {open ? <div className="topic-draft-text">{d.paragraphs.map((p, i) => <p key={i}>{p}</p>)}</div> : <p className="muted sem-summary">{d.paragraphs[0]?.slice(0, 220)}...</p>}
      <div className="topic-draft-bar">
        <button type="button" className="btn" onClick={() => setOpen(!open)}>{open ? t("Ringkas") : t("Selengkapnya")}</button>
        {confirm ? (
          <>
            <span className="muted">{t("Hapus draf ini?")}</span>
            <button type="button" className="btn" onClick={() => setConfirm(false)}>{t("Batal")}</button>
            <button type="button" className="btn btn-danger" onClick={onDelete}>{t("Hapus")}</button>
          </>
        ) : <button type="button" className="btn" onClick={() => setConfirm(true)}>{t("Hapus")}</button>}
      </div>
    </article>
  );
}
