import { useState, type FormEvent } from "react";
import { t } from "../../../i18n";
import { isDesktop } from "../../../lib/api";
import { deleteEvidenceAxis, saveEvidenceAxis, valueName, type AxisValue, type EvidenceAxis } from "../../../lib/apiEvidence";
import { formatInt } from "../../../lib/format";

const MAX_VALUES = 12;

interface Row {
  id: number | null;
  name: string;
  code: string | null;
  terms: string;
}

interface Props {
  /** null: a new axis. */
  axis: EvidenceAxis | null;
  onDone: () => void;
  onClose: () => void;
}

const empty = (): Row => ({ id: null, name: "", code: null, terms: "" });
const toRow = (v: AxisValue): Row => ({ id: v.id, name: valueName(v), code: v.code, terms: v.terms.join(", ") });

/** Names an axis and its categories, with the terms each is found by. */
export function AxisEditor({ axis, onDone, onClose }: Props) {
  const [name, setName] = useState(axis?.name ?? "");
  const [rows, setRows] = useState<Row[]>(axis ? axis.values.map(toRow) : [empty(), empty()]);
  const [confirm, setConfirm] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const country = axis?.kind === "country";
  const edit = (i: number, part: Partial<Row>) => setRows(rows.map((r, k) => (k === i ? { ...r, ...part } : r)));

  const run = async (task: () => Promise<unknown>) => {
    setError(null);
    try {
      if (isDesktop()) await task();
      onDone();
    } catch (e) {
      setError(e instanceof Error ? e.message : String(e));
    }
  };
  const save = (e: FormEvent) => {
    e.preventDefault();
    const values = rows.filter((r) => r.name.trim() || r.terms.trim())
      // Without terms, a category is found by its own name.
      .map((r) => ({ id: r.id, name: r.name, code: r.code, terms: country ? [] : (r.terms.trim() || r.name).split(/[,;\n]/).map((x) => x.trim()).filter(Boolean) }));
    void run(() => saveEvidenceAxis(axis?.id ?? null, name, axis?.kind ?? "terms", values));
  };
  return (
    <section className="pnl">
      <div className="ph">
        {axis ? t("Ubah kategori {name}", { name: axis.name }) : t("Aspek sendiri")}
        <button type="button" className="btn ev-close" onClick={onClose}>{t("Tutup")}</button>
      </div>
      <form className="ev-body" onSubmit={save}>
        <p className="muted ev-intro">
          {country ? t("Tulis nama negara dalam bahasa Indonesia atau Inggris. Bila teks tidak menyebut negara, negara penulis dipakai sebagai perkiraan.")
            : t("Pisahkan istilah dengan koma, dalam bahasa Indonesia dan Inggris bila perlu. Tanda * di akhir istilah mencakup semua akhirannya, misalnya survey* juga mengenali surveys.")}
        </p>
        <label className="field">{t("Nama aspek")}<input className="input" required maxLength={60} value={name} onChange={(e) => setName(e.target.value)} /></label>
        <ul className="ev-rows" data-country={country}>
          {rows.map((r, i) => (
            <li key={r.id ?? `new-${i}`}>
              <input className="input" maxLength={60} aria-label={t("Kategori {n}", { n: i + 1 })} placeholder={country ? t("Nama negara") : t("Nama kategori")} value={r.name} readOnly={country && r.code !== null}
                onChange={(e) => edit(i, { name: e.target.value })} />
              {country ? null : <textarea className="input" rows={2} maxLength={1300} aria-label={t("Istilah kategori {n}", { n: i + 1 })} placeholder={t("Istilah, pisahkan dengan koma")} value={r.terms} onChange={(e) => edit(i, { terms: e.target.value })} />}
              <button type="button" className="btn" disabled={rows.length <= 2} aria-label={t("Hapus kategori {n}", { n: i + 1 })} onClick={() => setRows(rows.filter((_, k) => k !== i))}>{t("Hapus")}</button>
            </li>
          ))}
        </ul>
        <div className="ev-actions">
          <button type="submit" className="btn btn-primary">{t("Simpan")}</button>
          <button type="button" className="btn" disabled={rows.length >= MAX_VALUES} onClick={() => setRows([...rows, empty()])}>{t("Tambah kategori")}</button>
          {axis && !confirm ? <button type="button" className="btn" onClick={() => setConfirm(true)}>{t("Hapus aspek")}</button> : null}
          {axis && confirm ? (
            <>
              <span>{t("Hapus aspek ini beserta {n} isian Anda?", { n: formatInt(axis.entries) })}</span>
              <button type="button" className="btn" onClick={() => setConfirm(false)}>{t("Batal")}</button>
              <button type="button" className="btn btn-danger" onClick={() => void run(() => deleteEvidenceAxis(axis.id))}>{t("Ya, hapus")}</button>
            </>
          ) : null}
        </div>
        {error ? <p className="delete-error" role="alert">{error}</p> : null}
      </form>
    </section>
  );
}
