import { useState } from "react";
import { t } from "../../../i18n";
import { isDesktop } from "../../../lib/api";
import { checkEvidenceCell, markEvidenceCell, saveEvidenceGap, type EvidenceCell } from "../../../lib/apiEvidence";
import type { CheckSummary } from "../../../lib/gapTypes";
import { CheckResult } from "../CheckResult";

interface Props {
  cell: EvidenceCell;
  /** Category ids. */
  row: number;
  col: number;
  topic: string;
  /** The table shows only part of the collection. */
  limited: boolean;
  onOpen: (key: string) => void;
  onChanged: () => void;
}

/** What to do with a cell: check recent literature, save it as a gap, or rule it out. */
export function CellActions({ cell, row, col, topic: suggested, limited, onOpen, onChanged }: Props) {
  const [topic, setTopic] = useState(cell.topic ?? suggested);
  const [busy, setBusy] = useState<"check" | "mark" | null>(null);
  const [check, setCheck] = useState<CheckSummary | null>(null);
  const [error, setError] = useState<string | null>(null);
  const idle = busy === null && isDesktop();

  const run = async (kind: "check" | "mark", task: () => Promise<void>) => {
    setBusy(kind);
    setError(null);
    try {
      await task();
    } catch (e) {
      setError(e instanceof Error ? e.message : String(e));
    } finally {
      setBusy(null);
    }
  };
  const search = () => run("check", async () => {
    const found = await checkEvidenceCell(row, col, topic);
    setCheck({ ...found, checkedAt: new Date().toISOString().slice(0, 19).replace("T", " ") });
    // The result of a saved gap is kept with it, so Gap Explorer has to follow.
    if (cell.gap) onChanged();
  });
  const mark = (irrelevant: boolean) => run("mark", async () => { await markEvidenceCell(row, col, irrelevant); onChanged(); });
  const save = () => run("mark", async () => { await saveEvidenceGap(row, col, topic); onChanged(); });

  const ruledOut = cell.state === "irrelevant";
  return (
    <div className="ev-act">
      {limited ? <p className="muted">{t("Celah disimpan dan diperiksa untuk seluruh koleksi, tanpa batasan aspek ketiga.")}</p> : null}
      <div className="ev-actions">
        {cell.gap ? (
          <>
            <button type="button" className="btn btn-primary" onClick={() => onOpen(cell.gap ?? "")}>{t("Buka di Gap Explorer")}</button>
            <button type="button" className="btn" disabled={!idle} onClick={() => void mark(false)}>{t("Hapus dari Gap Explorer")}</button>
          </>
        ) : ruledOut ? (
          <button type="button" className="btn" disabled={!idle} onClick={() => void mark(false)}>{t("Batalkan tanda tidak relevan")}</button>
        ) : (
          <button type="button" className="btn btn-primary" disabled={!idle} onClick={() => void save()}>{t("Simpan sebagai celah")}</button>
        )}
        {ruledOut ? null : <button type="button" className="btn" disabled={!idle} onClick={() => void mark(true)}>{t("Tandai tidak relevan")}</button>}
      </div>
      {ruledOut ? null : (
        <form className="ev-actions" onSubmit={(e) => { e.preventDefault(); void search(); }}>
          <label htmlFor="ev-topic">{t("Topik pencarian")}</label>
          <input id="ev-topic" className="input" maxLength={300} value={topic} onChange={(e) => setTopic(e.target.value)} />
          <button type="submit" className="btn" disabled={!idle}>{busy === "check" ? t("Mencari...") : t("Cek literatur terbaru")}</button>
          <span className="muted">{t("OpenAlex, 2 tahun terakhir. Tulis sebutan lain dengan pemisah koma, atau kosongkan untuk mencari di semua bidang.")}</span>
        </form>
      )}
      {error ? <p className="delete-error" role="alert">{error}</p> : null}
      {check ? <CheckResult check={check} limit={8} /> : null}
    </div>
  );
}
