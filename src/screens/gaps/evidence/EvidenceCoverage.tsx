import { t } from "../../../i18n";
import type { EvidenceAxis, EvidenceMapData } from "../../../lib/apiEvidence";
import { formatInt, formatPct } from "../../../lib/format";

interface Props {
  map: EvidenceMapData;
  row: EvidenceAxis;
  col: EvidenceAxis;
  onUnread: () => void;
}

/** How much of the collection the table rests on, and how much of that is read by AI; below the limit no cell is called a gap. */
export function EvidenceCoverage({ map, row, col, onUnread }: Props) {
  const unread = map.documents - map.both;
  return (
    <div className="ev-coverage" data-enough={map.enough}>
      <div>
        <strong>{t("{n} dari {all} dokumen terbaca pada kedua aspek ({pct})", { n: formatInt(map.both), all: formatInt(map.documents), pct: formatPct(map.both, map.documents) })}</strong>
        <span className="muted">
          {t("{a}: {x} dokumen. {b}: {y} dokumen.", { a: row.name, x: formatInt(map.onRows), b: col.name, y: formatInt(map.onCols) })}
          {map.byAi > 0 ? ` ${t("{n} dokumen yang terbaca pada kedua aspek memakai isian AI.", { n: formatInt(map.byAi) })}` : ""}
        </span>
        {map.enough ? null : (
          <span>{t("Calon celah baru ditampilkan setelah sedikitnya {pct} dokumen terbaca. Lengkapi dokumen yang belum terbaca, atau tambahkan istilah pada kategorinya.", { pct: formatPct(map.minCoverage * 100, 100) })}</span>
        )}
      </div>
      {unread > 0 ? <button type="button" className="btn" onClick={onUnread}>{t("Lihat {n} dokumen yang belum terbaca", { n: formatInt(unread) })}</button> : null}
    </div>
  );
}
