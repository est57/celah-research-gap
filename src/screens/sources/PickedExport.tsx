import { useState } from "react";
import { t } from "../../i18n";
import { isDesktop } from "../../lib/api";
import { exportDocumentsOf } from "../../lib/apiCollection";
import { formatInt } from "../../lib/format";

interface Props {
  kind: "authors" | "countries";
  picked: Set<string>;
  onClear: () => void;
}

/** Saves the documents of the rows ticked in the table below as RIS or BibTeX. */
export function PickedExport({ kind, picked, onClear }: Props) {
  const [busy, setBusy] = useState(false);
  const [note, setNote] = useState<{ text: string; error: boolean } | null>(null);
  const n = picked.size;

  const save = async (format: "ris" | "bibtex") => {
    if (!isDesktop()) return setNote({ text: t("Ekspor file hanya tersedia di aplikasi desktop."), error: true });
    setBusy(true);
    setNote(null);
    try {
      const r = await exportDocumentsOf(kind, format, [...picked]);
      if (r) setNote({ text: t("{n} dokumen tersimpan di {file}.", { n: formatInt(r.count), file: r.file }), error: false });
    } catch (e) {
      setNote({ text: e instanceof Error ? e.message : String(e), error: true });
    } finally {
      setBusy(false);
    }
  };

  return (
    <div className="picked-export">
      <span className="muted">
        {n ? t("{n} dipilih. Ekspor dokumennya:", { n: formatInt(n) })
          : kind === "authors" ? t("Centang penulis di tabel untuk mengekspor dokumennya ke RIS atau BibTeX.")
          : t("Centang negara di tabel untuk mengekspor dokumennya ke RIS atau BibTeX.")}
      </span>
      <button type="button" className="btn" disabled={!n || busy} onClick={() => void save("ris")}>{t("Ekspor RIS")}</button>
      <button type="button" className="btn" disabled={!n || busy} onClick={() => void save("bibtex")}>{t("Ekspor BibTeX")}</button>
      {n ? <button type="button" className="btn" onClick={onClear}>{t("Batalkan pilihan")}</button> : null}
      {note ? <span className={note.error ? "refs-error" : "muted"} role="status">{note.text}</span> : null}
    </div>
  );
}
