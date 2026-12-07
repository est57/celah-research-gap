import { useState } from "react";
import { isDesktop } from "../../lib/api";
import { exportDocumentsOf } from "../../lib/apiCollection";
import { formatInt } from "../../lib/format";
import { t } from "../../i18n";

const FORMATS = [
  { id: "csv", label: "CSV" },
  { id: "bibtex", label: "BibTeX" },
  { id: "ris", label: "RIS" },
] as const;

/** Saves the ticked documents as CSV, BibTeX or RIS through the native dialog. */
export function SelectionExport({ ids }: { ids: number[] }) {
  const [busy, setBusy] = useState(false);
  const [note, setNote] = useState<string | null>(null);
  const save = async (format: (typeof FORMATS)[number]["id"]) => {
    setBusy(true);
    setNote(null);
    try {
      const r = await exportDocumentsOf("selection", format, ids.map(String));
      if (r) setNote(t("{n} dokumen disimpan ke {file}", { n: formatInt(r.count), file: r.file }));
    } catch (e) {
      setNote(e instanceof Error ? e.message : String(e));
    } finally {
      setBusy(false);
    }
  };
  return (
    <span className="selection-export" role="group" aria-label={t("Ekspor dokumen terpilih")}>
      <span className="muted">{t("Ekspor")}</span>
      {FORMATS.map((f) => (
        <button key={f.id} type="button" className="btn" disabled={busy || !isDesktop()} onClick={() => void save(f.id)}>{f.label}</button>
      ))}
      {note ? <span className="muted" role="status">{note}</span> : null}
    </span>
  );
}
