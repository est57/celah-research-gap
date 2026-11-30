import { useMemo, useState, type CSSProperties, type ReactNode } from "react";
import { formatDecimal, formatInt } from "../../lib/format";
import type { JournalPick } from "../../lib/journalTypes";
import { t, tk } from "../../i18n";

/** Gap titles shown under a journal name before the rest is summarised. */
const SHOWN_GAPS = 2;
const PAGE = 50;

interface Col {
  label: string;
  title: string;
  cell: (j: JournalPick) => ReactNode;
  /** Hidden when the panel is narrow. */
  wide?: boolean;
}

const COLUMNS: Col[] = [
  { label: tk("Kuartil"), title: tk("Kuartil SJR jurnal"), cell: (j) => <span className="q-chip" data-q={j.quartile || "none"}>{j.quartile || "-"}</span> },
  { label: "SJR", title: tk("Nilai SJR jurnal"), cell: (j) => (j.sjr !== null ? formatDecimal(j.sjr, 2) : "-"), wide: true },
  { label: tk("Cocok"), title: tk("Dokumen jurnal ini yang cocok dengan celah"), cell: (j) => formatInt(j.matching) },
  { label: tk("Terbaru"), title: tk("Dokumen cocok dalam tiga tahun terakhir koleksi"), cell: (j) => formatInt(j.recent) },
  { label: tk("Sitasi"), title: tk("Total sitasi dokumen yang cocok"), cell: (j) => formatInt(j.citations), wide: true },
  { label: tk("Dok"), title: tk("Semua dokumen jurnal ini di koleksi"), cell: (j) => formatInt(j.documents), wide: true },
  { label: tk("Skor"), title: tk("Skor peringkat"), cell: (j) => formatDecimal(j.score, 1) },
];

function gapLine(gaps: string[]): string {
  const head = gaps.slice(0, SHOWN_GAPS).join("; ");
  return gaps.length > SHOWN_GAPS ? t("{gaps} +{n} lainnya", { gaps: head, n: gaps.length - SHOWN_GAPS }) : head;
}

/** Ranked target journals, all of them, searchable and paged; the rank stays the overall one. */
export function JournalTable({ rows }: { rows: JournalPick[] }) {
  const [query, setQuery] = useState("");
  const [page, setPage] = useState(0);
  const shown = useMemo(() => {
    const q = query.trim().toLowerCase();
    const ranked = rows.map((j, rank) => ({ j, rank }));
    return q ? ranked.filter(({ j }) => j.label.toLowerCase().includes(q) || j.gaps.some((g) => g.toLowerCase().includes(q))) : ranked;
  }, [rows, query]);
  const pages = Math.max(1, Math.ceil(shown.length / PAGE));
  const current = Math.min(page, pages - 1);
  const template = { "--cols": COLUMNS.length, "--cols-narrow": COLUMNS.filter((c) => !c.wide).length } as CSSProperties;
  const head = (c: Col) => (c.wide ? "cell-right ent-wide" : "cell-right");
  const cls = (c: Col) => `num ${head(c)}`;
  return (
    <div className="ent">
      <div className="ent-bar">
        <input className="input" type="search" maxLength={100} placeholder={t("Cari jurnal atau celah")} aria-label={t("Cari jurnal atau celah")} value={query}
          onChange={(e) => { setQuery(e.target.value); setPage(0); }} />
        <span className="muted">{t("{n} jurnal", { n: formatInt(shown.length) })}</span>
      </div>
      <div className="ent-table jr-table" role="table" aria-label={t("Jurnal tujuan")}>
        <div className="ent-row ent-head" role="row" style={template}>
          <span role="columnheader">#</span>
          <span role="columnheader">{t("Jurnal dan celah yang cocok")}</span>
          {COLUMNS.map((c) => <span key={c.label} role="columnheader" className={head(c)} title={t(c.title)}>{t(c.label)}</span>)}
        </div>
        {shown.slice(current * PAGE, (current + 1) * PAGE).map(({ j, rank }) => (
          <div key={j.label} className="ent-row jr-row" role="row" style={template}>
            <span className="num muted" role="cell">{rank + 1}</span>
            <span className="jr-name" role="cell">
              <span className="ent-name" title={j.label}>{j.label}</span>
              <span className="jr-gaps muted" title={j.gaps.join("; ")}>{gapLine(j.gaps)}</span>
            </span>
            {COLUMNS.map((c) => <span key={c.label} role="cell" className={cls(c)}>{c.cell(j)}</span>)}
          </div>
        ))}
        {shown.length === 0 ? <p className="muted ent-empty">{t("Tidak ada yang cocok.")}</p> : null}
      </div>
      {pages > 1 ? (
        <div className="pager">
          <button type="button" className="btn" disabled={current === 0} onClick={() => setPage(current - 1)}>{t("Sebelumnya")}</button>
          <span className="num muted">{`${current + 1} / ${pages}`}</span>
          <button type="button" className="btn" disabled={current >= pages - 1} onClick={() => setPage(current + 1)}>{t("Berikutnya")}</button>
        </div>
      ) : null}
    </div>
  );
}
