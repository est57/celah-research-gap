import { useState } from "react";
import { t } from "../../../i18n";
import { valueName, type CellState, type EvidenceAxis, type EvidenceMapData, type Pick } from "../../../lib/apiEvidence";
import { STATE_LABEL, unusedValues } from "../../../lib/evidenceLabels";
import { formatDecimal, formatInt } from "../../../lib/format";

interface Props {
  map: EvidenceMapData;
  row: EvidenceAxis;
  col: EvidenceAxis;
  pick: Pick | null;
  onPick: (pick: Pick) => void;
}

/** The crossed table; it scrolls sideways inside its own box when it is wide. */
export function EvidenceTable({ map, row, col, pick, onPick }: Props) {
  const most = Math.max(1, ...map.cells.flat().map((c) => c.observed));
  const [all, setAll] = useState(false);
  const { emptyRow, emptyCol, unused, canShorten } = unusedValues(map, row, col);
  const short = !all && canShorten;
  return (
    <>
      <div className="ev-scroll">
        <table className="ev-table">
          <thead>
            <tr><td />{col.values.map((c, j) => (short && emptyCol[j] ? null : <th key={c.id} scope="col">{valueName(c)}</th>))}</tr>
          </thead>
          <tbody>
            {row.values.map((r, i) => (short && emptyRow[i] ? null : (
              <tr key={r.id}>
                <th scope="row">{valueName(r)}</th>
                {col.values.map((c, j) => {
                  if (short && emptyCol[j]) return null;
                  const cell = map.cells[i][j];
                  const chosen = pick?.kind === "cell" && pick.row === r.id && pick.col === c.id;
                  const expected = t("perkiraan {n}", { n: formatDecimal(cell.expected) });
                  return (
                    <td key={c.id}>
                      <button type="button" className="ev-cell" data-state={cell.state} aria-pressed={chosen}
                        style={cell.state === "filled" ? { ["--ev-fill" as string]: `${Math.round(8 + 32 * (cell.observed / most))}%` } : undefined}
                        aria-label={`${valueName(r)}, ${valueName(c)}: ${t("{n} dokumen", { n: formatInt(cell.observed) })}, ${expected}. ${t(STATE_LABEL[cell.state])}${cell.gap ? `, ${t("tersimpan")}` : ""}`}
                        onClick={() => onPick({ kind: "cell", row: r.id ?? 0, col: c.id ?? 0 })}>
                        <span className="num">{formatInt(cell.observed)}</span>
                        <span className="ev-expected">{expected}</span>
                        {cell.gap ? <span className="ev-saved">{t("tersimpan")}</span> : null}
                      </button>
                    </td>
                  );
                })}
              </tr>
            )))}
          </tbody>
        </table>
      </div>
      {unused.length ? (
        <div className="ev-actions">
          <span className="muted">{t("Belum ada dokumen yang terbaca pada kedua aspek untuk: {names}.", { names: unused.map(valueName).join(", ") })}</span>
          <button type="button" className="btn" onClick={() => setAll(!all)}>{all ? t("Sembunyikan dari tabel") : t("Tampilkan dalam tabel")}</button>
        </div>
      ) : null}
      <ul className="ev-legend muted">
        {(Object.keys(STATE_LABEL) as CellState[]).map((s) => <li key={s}><span className="ev-key" data-state={s} aria-hidden="true" />{t(STATE_LABEL[s])}</li>)}
      </ul>
    </>
  );
}
