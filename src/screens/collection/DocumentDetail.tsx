import { useEffect, useState } from "react";
import { OpenDocButton } from "../../components/OpenDocButton";
import { NoticeButton } from "../../components/NoticeButton";
import { RetractionBadge } from "../../components/RetractionBadge";
import { useDocLinks } from "../../hooks/useDocLinks";
import { t } from "../../i18n";
import { isDesktop } from "../../lib/api";
import { documentDetail, saveDocumentNote, type DocDetail, type TagCount } from "../../lib/apiNotes";
import { PdfPanel } from "./PdfPanel";
import type { PaperRow } from "../../lib/types";

interface Props {
  /** The row clicked in the table, shown at once and in the preview. */
  row: PaperRow;
  tags: TagCount[];
  onClose: () => void;
  onSaved: () => void;
}

const split = (text: string) => text.split(/[,;]/).map((s) => s.trim()).filter(Boolean);

/** One document beside the table: details, the researcher's note and tags. */
export function DocumentDetail({ row, tags, onClose, onSaved }: Props) {
  const [doc, setDoc] = useState<DocDetail | null>(null);
  const [note, setNote] = useState("");
  const [tagText, setTagText] = useState("");
  const [status, setStatus] = useState<{ text: string; error: boolean } | null>(null);
  const links = useDocLinks([row.id]).get(row.id);
  const desktop = isDesktop();

  useEffect(() => {
    setStatus(null);
    const show = (d: DocDetail | null) => {
      setDoc(d);
      setNote(d?.note ?? "");
      setTagText(d?.tags.join(", ") ?? row.tags?.split("; ").join(", ") ?? "");
    };
    if (!desktop) return show(null);
    documentDetail(row.id).then(show).catch((e: unknown) => setStatus({ text: e instanceof Error ? e.message : String(e), error: true }));
  }, [row.id, row.tags, desktop]);

  const save = async () => {
    if (!desktop) return setStatus({ text: t("Pratinjau browser: catatan tidak disimpan."), error: true });
    try {
      await saveDocumentNote(row.id, note, split(tagText));
      setStatus({ text: t("Catatan tersimpan."), error: false });
      onSaved();
    } catch (e) {
      setStatus({ text: e instanceof Error ? e.message : String(e), error: true });
    }
  };

  return (
    <aside className="inspector doc-detail" aria-label={t("Detail dokumen")}>
      <div className="ph">
        {t("Detail dokumen")}
        <button type="button" className="btn doc-detail-close" onClick={onClose}>{t("Tutup")}</button>
      </div>
      <div className="doc-detail-body">
        {row.retraction ? <span className="doc-title-cell"><RetractionBadge status={row.retraction} /><NoticeButton id={row.id} /></span> : null}
        <strong className="doc-detail-title">{row.title}</strong>
        <span className="muted">{[row.authors, row.year, row.sourceName, row.origin].filter(Boolean).join(" · ")}</span>
        {doc?.doi ? <span className="num muted select">{`DOI ${doc.doi}`}</span> : null}
        <OpenDocButton links={links} />
        {doc?.abstractText ? <p className="doc-detail-abstract">{doc.abstractText}</p> : <p className="muted">{t("Abstrak belum tersedia.")}</p>}
        {doc?.keywords ? <span className="muted doc-detail-keys">{doc.keywords}</span> : null}
        <PdfPanel key={row.id} id={row.id} title={row.title} />
        <label className="field">
          {t("Catatan")}
          <textarea className="input doc-detail-note" rows={5} maxLength={4000} value={note}
            placeholder={t("mis. kutip di bab 2, metode mirip dengan penelitian saya")} onChange={(e) => setNote(e.target.value)} />
        </label>
        <label className="field">
          {t("Tag (pisahkan dengan koma)")}
          <input className="input" list="doc-tag-list" maxLength={500} value={tagText} placeholder={t("mis. sudah dibaca, bab 2")}
            onChange={(e) => setTagText(e.target.value)} />
          <datalist id="doc-tag-list">{tags.map((x) => <option key={x.tag} value={x.tag} />)}</datalist>
        </label>
        <div className="about-actions">
          <button type="button" className="btn btn-primary" onClick={() => void save()}>{t("Simpan catatan")}</button>
          {status ? <span className={status.error ? "refs-error" : "muted"} role="status">{status.text}</span> : null}
        </div>
      </div>
    </aside>
  );
}
