import { useEffect, useRef, useState } from "react";
import { t } from "../../../i18n";
import { isDesktop } from "../../../lib/api";
import { evidenceDocuments, valueName, type EvidenceAxis, type EvidenceDocPage, type EvidenceMapData, type Pick } from "../../../lib/apiEvidence";
import { formatInt } from "../../../lib/format";
import { CellActions } from "./CellActions";
import { EvidenceDocCard } from "./EvidenceDocCard";

const sample = import.meta.env.DEV ? () => import("../../../dev/sampleEvidence") : null;

interface Props {
  row: EvidenceAxis;
  col: EvidenceAxis;
  map: EvidenceMapData;
  pick: Pick;
  within: number | null;
  topic: string;
  /** Raised after every change, so the list follows. */
  rev: number;
  onChanged: () => void;
  onClose: () => void;
  /** Opens the saved gap in Gap Explorer. */
  onOpen: (key: string) => void;
  /** A gap was saved or removed. */
  onGaps: () => void;
}

/** Documents of the chosen cell, those not yet read on both axes, or those AI answered. */
export function EvidenceDocs({ row, col, map, pick, within, topic, rev, onChanged, onClose, onOpen, onGaps }: Props) {
  const panel = useRef<HTMLElement>(null);
  const [page, setPage] = useState(0);
  const [data, setData] = useState<EvidenceDocPage | null>(null);
  const [error, setError] = useState<string | null>(null);
  useEffect(() => {
    let live = true;
    const get = isDesktop() ? evidenceDocuments(row.id, col.id, within, pick, page) : sample?.().then((m) => m.SAMPLE_DOCS);
    get?.then((d) => {
      if (!live) return;
      setData(d);
      setError(null);
      // The last document of the last page may have moved elsewhere.
      if (d.docs.length === 0 && page > 0) setPage(page - 1);
    }).catch((e: unknown) => { if (live) setError(e instanceof Error ? e.message : String(e)); });
    return () => { live = false; };
  }, [row.id, col.id, within, pick, page, rev]);

  // The list opens under a tall table, where a button above it would seem to do nothing.
  const loaded = data !== null;
  useEffect(() => { if (loaded) panel.current?.scrollIntoView({ block: pick.kind === "cell" ? "nearest" : "start" }); }, [pick, loaded]);

  const i = pick.kind === "cell" ? row.values.findIndex((v) => v.id === pick.row) : -1;
  const j = pick.kind === "cell" ? col.values.findIndex((v) => v.id === pick.col) : -1;
  const cell = map.cells[i]?.[j];
  const pages = Math.max(1, Math.ceil((data?.total ?? 0) / (data?.size ?? 1)));
  const note = pick.kind === "ai" ? t("Cocokkan setiap kategori dengan kutipannya. Bila keliru, perbaiki melalui Periksa kategori; isian Anda selalu didahulukan.")
    : !cell ? t("Isi kategorinya agar dokumen ini ikut dihitung.")
    : cell.state === "candidate" ? t("Gabungan ini lebih jarang daripada perkiraan. Periksa dahulu apakah gabungannya masuk akal untuk diteliti.")
    : cell.state === "pending" ? t("Gabungan ini tampak jarang, tetapi cakupan pembacaannya belum cukup untuk menyimpulkan.")
    : cell.state === "unsure" ? t("Jumlah dokumennya belum cukup untuk dinilai. Dokumen yang sedikit di sini masih dapat terjadi secara kebetulan.")
    : cell.state === "irrelevant" ? t("Anda menandai gabungan ini tidak relevan, sehingga tidak dihitung sebagai celah.")
    : t("Gabungan ini sudah cukup banyak dibahas dalam koleksi.");
  return (
    <section className="pnl" ref={panel}>
      <div className="ph">
        {cell ? `${valueName(row.values[i])} × ${valueName(col.values[j])}` : pick.kind === "ai" ? t("Dokumen yang dibaca AI") : t("Dokumen yang belum terbaca")}
        <button type="button" className="btn ev-close" onClick={onClose}>{t("Tutup")}</button>
      </div>
      <div className="ev-body">
        <p className="ev-note">{note}</p>
        {cell && pick.kind === "cell" ? (
          <CellActions cell={cell} row={pick.row} col={pick.col} topic={topic} limited={within !== null}
            onOpen={onOpen} onChanged={() => { onChanged(); onGaps(); }} />
        ) : null}
        {error ? <p className="delete-error" role="alert">{error}</p> : null}
        {data?.docs.length === 0 ? <p className="muted ev-note">{t("Belum ditemukan dokumen dalam koleksi ini.")}</p> : null}
        <ul className="ev-docs">
          {data?.docs.map((d) => <EvidenceDocCard key={d.paperId} doc={d} axes={[row, col]} onChanged={onChanged} />)}
        </ul>
        {data && pages > 1 ? (
          <div className="ev-actions">
            <button type="button" className="btn" disabled={page === 0} onClick={() => setPage(page - 1)}>{t("Sebelumnya")}</button>
            <span className="muted">{t("Halaman {page} dari {pages}", { page: formatInt(page + 1), pages: formatInt(pages) })}</span>
            <button type="button" className="btn" disabled={page + 1 >= pages} onClick={() => setPage(page + 1)}>{t("Berikutnya")}</button>
          </div>
        ) : null}
      </div>
    </section>
  );
}
