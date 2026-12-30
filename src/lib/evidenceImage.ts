// The evidence map as a standalone SVG: always in light colors, with the coverage and the
// rule written under the table so the figure can be read on its own.
import { t } from "../i18n";
import { STATE_LABEL, unusedValues } from "./evidenceLabels";
import { valueName, type CellState, type EvidenceAxis, type EvidenceMapData } from "./apiEvidence";
import type { SvgImage } from "./chartExport";
import { formatDecimal, formatInt, formatPct } from "./format";

const PAD = 20;
const HEAD = 170;
const [CELL_W, CELL_H, GAP] = [104, 46, 4];
const INK = "#1c2128";
const SOFT = "#5e6773";
const BOX: Record<CellState, string> = {
  filled: 'stroke="#e3e6ea"',
  candidate: 'fill="#fbe9df" stroke="#d9622b" stroke-width="2"',
  pending: 'fill="#ffffff" stroke="#d9622b" stroke-dasharray="4 3"',
  unsure: 'fill="#ffffff" stroke="#e3e6ea"',
  irrelevant: 'fill="#eef0f3" stroke="#d3d7dd"',
};

const escape = (s: string) => s.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;").replace(/"/g, "&quot;");

/** Words broken into lines of about `max` characters. */
export function wrap(text: string, max: number): string[] {
  const lines: string[] = [];
  for (const word of text.split(" ")) {
    const last = lines[lines.length - 1];
    if (last !== undefined && last.length + word.length < max) lines[lines.length - 1] = `${last} ${word}`;
    else lines.push(word);
  }
  return lines;
}

export function evidenceImage(map: EvidenceMapData, row: EvidenceAxis, col: EvidenceAxis, limited: string | null): SvgImage {
  const out: string[] = [];
  const text = (x: number, y: number, s: string, size: number, more = "") =>
    out.push(`<text x="${x}" y="${y}" font-size="${size}" fill="${INK}" ${more}>${escape(s)}</text>`);
  // Categories without a document are named under the table, as on screen, not drawn.
  const { emptyRow, emptyCol, unused, canShorten } = unusedValues(map, row, col);
  const [rows, cols] = [row.values.map((_, i) => i).filter((i) => !canShorten || !emptyRow[i]), col.values.map((_, j) => j).filter((j) => !canShorten || !emptyCol[j])];
  const width = Math.max(PAD * 2 + HEAD + cols.length * (CELL_W + GAP), 640);
  const most = Math.max(1, ...map.cells.flat().map((c) => c.observed));
  let y = PAD + 14;
  for (const line of wrap(t("{a} dan {b}", { a: row.name, b: col.name }), Math.floor(width / 9))) { text(PAD, y, line, 15, 'font-weight="600"'); y += 19; }
  if (limited) { text(PAD, y, `${t("Batasi pada")}: ${limited}`, 11.5); y += 17; }

  const heads = cols.map((j) => wrap(valueName(col.values[j]), 17));
  const tall = Math.max(...heads.map((h) => h.length));
  heads.forEach((lines, j) => lines.forEach((line, k) =>
    text(PAD + HEAD + j * (CELL_W + GAP) + CELL_W / 2, y + 12 + (tall - lines.length + k) * 13, line, 11, 'text-anchor="middle" font-weight="600"')));
  y += tall * 13 + 12;

  rows.forEach((i) => {
    const lines = wrap(valueName(row.values[i]), 26);
    lines.forEach((line, k) => text(PAD, y + CELL_H / 2 + 4 + (k - (lines.length - 1) / 2) * 13, line, 11, 'font-weight="600"'));
    cols.forEach((j, at) => {
      const c = map.cells[i][j];
      const x = PAD + HEAD + at * (CELL_W + GAP);
      const shade = c.state === "filled" ? ` fill="#2456a6" fill-opacity="${(0.08 + 0.32 * (c.observed / most)).toFixed(2)}"` : "";
      out.push(`<rect x="${x}" y="${y}" width="${CELL_W}" height="${CELL_H}" rx="3" ${BOX[c.state]}${shade}/>`);
      if (c.state === "irrelevant") out.push(`<line x1="${x}" y1="${y + CELL_H}" x2="${x + CELL_W}" y2="${y}" stroke="#98a1ab"/>`);
      text(x + CELL_W / 2, y + 21, formatInt(c.observed), 14, 'text-anchor="middle"');
      text(x + CELL_W / 2, y + 36, t("perkiraan {n}", { n: formatDecimal(c.expected) }), 10, 'text-anchor="middle"');
    });
    y += CELL_H + GAP;
  });

  y += 12;
  let x = PAD;
  for (const s of Object.keys(STATE_LABEL) as CellState[]) {
    const label = t(STATE_LABEL[s]);
    const room = 34 + label.length * 6.2;
    if (x + room > width - PAD) { x = PAD; y += 18; }
    out.push(`<rect x="${x}" y="${y}" width="12" height="12" rx="2" ${BOX[s]}${s === "filled" ? ' fill="#2456a6" fill-opacity="0.3"' : ""}/>`);
    text(x + 18, y + 10, label, 11);
    x += room;
  }
  y += 32;
  const notes = [
    ...(canShorten && unused.length ? [t("Belum ada dokumen yang terbaca pada kedua aspek untuk: {names}.", { names: unused.map(valueName).join(", ") })] : []),
    t("{n} dari {all} dokumen terbaca pada kedua aspek ({pct})", { n: formatInt(map.both), all: formatInt(map.documents), pct: formatPct(map.both, map.documents) }) + "." + (map.byAi > 0 ? ` ${t("{n} dokumen yang terbaca pada kedua aspek memakai isian AI.", { n: formatInt(map.byAi) })}` : ""),
    t("Calon celah: perkiraan sedikitnya 3 dokumen, jumlah dokumen paling banyak separuh perkiraan, peluang kebetulan paling besar 5% per sel (uji eksak Fisher satu arah), dan cakupan sedikitnya {pct}.", { pct: formatPct(map.minCoverage * 100, 100) }),
  ];
  for (const line of notes.flatMap((n) => wrap(n, Math.floor((width - PAD * 2) / 5.6)))) {
    out.push(`<text x="${PAD}" y="${y}" font-size="10.5" fill="${SOFT}">${escape(line)}</text>`);
    y += 15;
  }
  const height = Math.round(y + PAD - 8);
  return {
    text: `<svg xmlns="http://www.w3.org/2000/svg" width="${width}" height="${height}" viewBox="0 0 ${width} ${height}" font-family="Helvetica, Arial, sans-serif"><rect width="100%" height="100%" fill="#ffffff"/>${out.join("")}</svg>`,
    width,
    height,
  };
}
