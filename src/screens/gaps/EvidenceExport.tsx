import { useState } from "react";
import { isDesktop } from "../../lib/api";
import { exportDocumentsOf } from "../../lib/apiCollection";
import { formatInt } from "../../lib/format";
import { t } from "../../i18n";

/** Saves a gap's supporting documents as RIS or BibTeX, to import into Zotero or Mendeley. */
export function EvidenceExport({ paperIds }: { paperIds: number[] }) {
  const [status, setStatus] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  if (!isDesktop() || paperIds.length === 0) return null;

  const save = async (format: "ris" | "bibtex") => {
    setBusy(true);
    setStatus(null);
    try {
      const r = await exportDocumentsOf("papers", format, paperIds.map(String));
      setStatus(r ? t("{n} dokumen disimpan ke {file}", { n: formatInt(r.count), file: r.file }) : null);
    } catch (e) {
      setStatus(e instanceof Error ? e.message : String(e));
    } finally {
      setBusy(false);
    }
  };
  return (
    <div className="evidence-export">
      <button type="button" className="btn" disabled={busy} onClick={() => void save("ris")}
        title={t("Untuk Zotero, Mendeley, atau EndNote")}>{t("Ekspor RIS")}</button>
      <button type="button" className="btn" disabled={busy} onClick={() => void save("bibtex")}>{t("Ekspor BibTeX")}</button>
      {status ? <span className="muted" role="status">{status}</span> : null}
    </div>
  );
}
