import { useState } from "react";
import { t } from "../../i18n";
import { call, isDesktop } from "../../lib/api";
import type { StructureParams } from "../../lib/structureTypes";

type Format = "pajek" | "graphml";

/** Saves the network shown above for VOSviewer (Pajek .net) or Gephi (GraphML). */
export function NetworkFileExport({ params }: { params: StructureParams }) {
  const [busy, setBusy] = useState(false);
  const [note, setNote] = useState<{ text: string; error: boolean } | null>(null);

  const save = async (format: Format) => {
    if (!isDesktop()) return setNote({ text: t("Ekspor file hanya tersedia di aplikasi desktop."), error: true });
    setBusy(true);
    setNote(null);
    try {
      const r = await call<{ file: string; count: number } | null>("export_network", { params, format });
      if (r) setNote({ text: t("Tersimpan: {file}", { file: r.file }), error: false });
    } catch (e) {
      setNote({ text: e instanceof Error ? e.message : String(e), error: true });
    } finally {
      setBusy(false);
    }
  };

  return (
    <div className="net-files">
      <span className="muted">{t("Buka di alat lain:")}</span>
      <button type="button" className="btn" disabled={busy} onClick={() => void save("pajek")}>{t("VOSviewer (.net)")}</button>
      <button type="button" className="btn" disabled={busy} onClick={() => void save("graphml")}>{t("Gephi (.graphml)")}</button>
      {note ? <span className={note.error ? "refs-error" : "muted"} role="status">{note.text}</span> : null}
    </div>
  );
}
