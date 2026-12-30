import { useState } from "react";
import { t } from "../../../i18n";
import { isDesktop } from "../../../lib/api";
import { saveImage } from "../../../lib/apiEntities";
import { exportEvidenceMap, valueName, type EvidenceAxis, type EvidenceMapData } from "../../../lib/apiEvidence";
import { svgToPng } from "../../../lib/chartExport";
import { evidenceImage } from "../../../lib/evidenceImage";

interface Props {
  map: EvidenceMapData;
  row: EvidenceAxis;
  col: EvidenceAxis;
  within: number | null;
  axes: EvidenceAxis[];
}

/** Saves the whole table as CSV, or as an image that carries its coverage and rule. */
export function EvidenceExport({ map, row, col, within, axes }: Props) {
  const [busy, setBusy] = useState(false);
  const [note, setNote] = useState<string | null>(null);

  const save = async (kind: "csv" | "svg" | "png") => {
    setBusy(true);
    setNote(null);
    try {
      let file: string | null;
      if (kind === "csv") file = await exportEvidenceMap(row.id, col.id, within);
      else {
        const third = axes.find((a) => a.values.some((v) => v.id === within));
        const value = third?.values.find((v) => v.id === within);
        const image = evidenceImage(map, row, col, third && value ? `${third.name}: ${valueName(value)}` : null);
        const data = kind === "svg" ? new TextEncoder().encode(image.text) : await svgToPng(image);
        file = await saveImage(kind, data, `${t("Peta bukti")} ${row.name} ${col.name}`);
      }
      setNote(file ? t("Tersimpan: {file}", { file }) : null);
    } catch (e) {
      setNote(e instanceof Error ? e.message : String(e));
    } finally {
      setBusy(false);
    }
  };
  const button = (kind: "csv" | "svg" | "png", label: string, title: string) => (
    <button type="button" className="btn chart-export-btn" disabled={busy || !isDesktop()} onClick={() => void save(kind)} title={title}>{label}</button>
  );
  return (
    <span className="chart-export">
      {note ? <span className="muted chart-export-note" role="status">{note}</span> : null}
      {button("csv", "CSV", t("Simpan tabel sebagai CSV"))}
      {button("svg", "SVG", t("Simpan sebagai SVG (vektor)"))}
      {button("png", "PNG", t("Simpan sebagai PNG resolusi 2x"))}
    </span>
  );
}
