import { useState, type ReactNode } from "react";
import { ScreenMessage } from "../../components/ScreenMessage";
import { useMatrix } from "../../hooks/useMatrix";
import { PAGE_SIZES } from "../../hooks/usePapers";
import { isDesktop } from "../../lib/api";
import { exportMatrix, MATRIX_COLUMNS, MATRIX_LABEL, saveMatrixCell, type MatrixColumn } from "../../lib/apiMatrix";
import { formatInt } from "../../lib/format";
import { t } from "../../i18n";
import { MatrixCell } from "./MatrixCell";
import { MatrixAi } from "./MatrixAi";

/** Literature matrix for the review chapter: one row per included document, five columns. */
export function MatrixView({ version }: { version: number }) {
  const [query, setQuery] = useState("");
  const [page, setPage] = useState(0);
  const [size, setSize] = useState<number>(PAGE_SIZES[0]);
  const [status, setStatus] = useState<string | null>(null);
  const { data, error, loading, sample, reload } = useMatrix(version, query, page, size);
  const pages = Math.max(1, Math.ceil((data?.total ?? 0) / size));

  const save = async (paperId: number, col: MatrixColumn, text: string) => {
    if (!isDesktop()) return true;
    try {
      await saveMatrixCell(paperId, col, text);
      return true;
    } catch (e) {
      setStatus(e instanceof Error ? e.message : String(e));
      return false;
    }
  };
  const download = async () => {
    setStatus(null);
    try {
      const r = await exportMatrix();
      setStatus(r ? t("{n} baris disimpan ke {file}", { n: formatInt(r.count), file: r.file }) : t("Penyimpanan dibatalkan."));
    } catch (e) {
      setStatus(e instanceof Error ? e.message : String(e));
    }
  };

  let content: ReactNode;
  if (error) content = <ScreenMessage><span role="alert">{error}</span></ScreenMessage>;
  else if (!data) content = <ScreenMessage>{loading ? t("Menyusun matriks...") : ""}</ScreenMessage>;
  else if (data.rows.length === 0) content = <ScreenMessage>{t("Belum ada dokumen yang cocok.")}</ScreenMessage>;
  else {
    content = (
          <div className="matrix-wrap">
            <table className="matrix-table">
              <thead>
                <tr><th>{t("Dokumen")}</th>{MATRIX_COLUMNS.map((c) => <th key={c}>{t(MATRIX_LABEL[c])}</th>)}</tr>
              </thead>
              <tbody>
                {data.rows.map((r) => (
                  <tr key={r.paperId}>
                    <td className="matrix-doc">
                      <strong>{r.title}</strong>
                      <span className="muted">{[r.authors, r.year, r.source].filter(Boolean).join(" · ")}</span>
                    </td>
                    {MATRIX_COLUMNS.map((c, i) => (
                      <td key={c}>
                        <MatrixCell text={r.cells[i]} origin={r.origin[i]} source={r.sources[i]} label={`${t(MATRIX_LABEL[c])}: ${r.title}`}
                          onSave={(text) => save(r.paperId, c, text)} />
                      </td>
                    ))}
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
    );
  }

  return (
    <div className="matrix-screen">
      <div className="matrix-bar">
        <label htmlFor="matrix-q" className="sr-only">{t("Cari judul")}</label>
        <input id="matrix-q" className="input" type="search" maxLength={200} placeholder={t("Cari judul")} value={query}
          onChange={(e) => { setQuery(e.target.value); setPage(0); }} />
        <span className="muted">{t("{n} dokumen (yang tidak dikeluarkan saat skrining)", { n: formatInt(data?.total ?? 0) })}</span>
        <button type="button" className="btn" disabled={!isDesktop()} onClick={() => void download()}>{t("Ekspor CSV")}</button>
      </div>
      <MatrixAi onDone={reload} />
      <p className="muted matrix-intro">{t("Sel bercetak tebal diisi oleh Anda, sel bergaris biru diisi AI dari abstrak atau PDF, dan sel berwarna pudar merupakan draf otomatis dari abstrak. Klik sel untuk mengubahnya. Isian Anda tidak akan ditimpa oleh AI, dan sel yang dikosongkan kembali ke draf.")}</p>
      {sample ? <div className="notice">{t("Pratinjau browser: angka di halaman ini adalah data contoh.")}</div> : null}
      {status ? <p className="muted" role="status">{status}</p> : null}
      {content}
      <div className="pager">
        <span className="muted">{t("Halaman {page} dari {pages}", { page: page + 1, pages })}</span>
        <label className="pager-size muted">
          {t("Baris per halaman")}
          <select className="input" value={size} onChange={(e) => { setSize(Number(e.target.value)); setPage(0); }}>
            {PAGE_SIZES.map((n) => <option key={n} value={n}>{n}</option>)}
          </select>
        </label>
        <button type="button" className="btn" style={{ marginLeft: "auto" }} disabled={page === 0 || loading} onClick={() => setPage(page - 1)}>{t("Sebelumnya")}</button>
        <button type="button" className="btn" disabled={page + 1 >= pages || loading} onClick={() => setPage(page + 1)}>{t("Berikutnya")}</button>
      </div>
    </div>
  );
}
