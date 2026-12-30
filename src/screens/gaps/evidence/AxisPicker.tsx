import { t } from "../../../i18n";
import { valueName, type EvidenceAxis } from "../../../lib/apiEvidence";

interface Props {
  axes: EvidenceAxis[];
  row: EvidenceAxis | undefined;
  col: EvidenceAxis | undefined;
  /** Category of a third aspect the table is limited to. */
  within: number | null;
  onLimit: (value: number | null) => void;
  onChoose: (row: number, col: number) => void;
  onEdit: (axis: EvidenceAxis) => void;
  onAdd: () => void;
}

/** Chooses the two axes; picking the axis of the other side swaps them. */
export function AxisPicker({ axes, row, col, within, onLimit, onChoose, onEdit, onAdd }: Props) {
  if (!row || !col) return null;
  const side = (id: string, label: string, value: EvidenceAxis, other: EvidenceAxis, choose: (next: number, rest: number) => void) => (
    <div className="ev-side">
      <label htmlFor={id}>{label}</label>
      <select id={id} className="input" value={value.id}
        onChange={(e) => { const next = Number(e.target.value); choose(next, next === other.id ? value.id : other.id); }}>
        {axes.map((a) => <option key={a.id} value={a.id}>{a.name}</option>)}
      </select>
      <button type="button" className="btn" onClick={() => onEdit(value)} aria-label={t("Ubah kategori {name}", { name: value.name })}>{t("Ubah kategori")}</button>
    </div>
  );
  const others = axes.filter((a) => a.id !== row.id && a.id !== col.id);
  return (
    <div className="ev-picker">
      {side("ev-row", t("Baris"), row, col, (next, rest) => onChoose(next, rest))}
      {side("ev-col", t("Kolom"), col, row, (next, rest) => onChoose(rest, next))}
      {others.length ? (
        <div className="ev-side">
          <label htmlFor="ev-within">{t("Batasi pada")}</label>
          <select id="ev-within" className="input" value={within ?? ""} onChange={(e) => onLimit(e.target.value ? Number(e.target.value) : null)}>
            <option value="">{t("Semua dokumen")}</option>
            {others.map((a) => (
              <optgroup key={a.id} label={a.name}>
                {a.values.map((v) => <option key={v.id} value={v.id ?? ""}>{valueName(v)}</option>)}
              </optgroup>
            ))}
          </select>
        </div>
      ) : null}
      <button type="button" className="btn" onClick={onAdd}>{t("Tambah aspek")}</button>
    </div>
  );
}
