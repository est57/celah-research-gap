import { tk } from "../i18n";
import type { CellState, EvidenceAxis, EvidenceMapData } from "./apiEvidence";

/** In the order of the legend. */
export const STATE_LABEL: Record<CellState, string> = {
  filled: tk("Terisi"),
  candidate: tk("Calon celah"),
  pending: tk("Jarang, cakupan belum cukup"),
  unsure: tk("Belum dapat dinilai"),
  irrelevant: tk("Tidak relevan"),
};

/**
 * Categories without a document: every document read on both aspects is counted in some
 * cell of its category, so a category whose cells are all 0 has none.
 */
export function unusedValues(map: EvidenceMapData, row: EvidenceAxis, col: EvidenceAxis) {
  const emptyRow = row.values.map((_, i) => map.cells[i].every((c) => c.observed === 0));
  const emptyCol = col.values.map((_, j) => map.cells.every((r) => r[j].observed === 0));
  const unused = [...row.values.filter((_, i) => emptyRow[i]), ...col.values.filter((_, j) => emptyCol[j])];
  // With nothing on both aspects there is no table left to shorten.
  return { emptyRow, emptyCol, unused, canShorten: map.cells.flat().some((c) => c.observed > 0) };
}
