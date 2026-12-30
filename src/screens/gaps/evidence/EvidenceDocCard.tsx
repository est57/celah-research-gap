import { useState } from "react";
import { t, tk } from "../../../i18n";
import { isDesktop } from "../../../lib/api";
import { setEvidenceEntry, valueName, type DocPlace, type EvidenceAxis, type EvidenceDoc } from "../../../lib/apiEvidence";

const ORIGIN = { user: tk("diisi peneliti"), ai: tk("dibaca AI"), text: tk("draf dari judul dan abstrak"), author: tk("perkiraan dari negara penulis"), "": "" } as const;

function summary(axis: EvidenceAxis, p: DocPlace): string {
  const names = axis.values.filter((v) => v.id !== null && p.values.includes(v.id)).map(valueName);
  if (names.length) return names.join(", ");
  if (p.origin === "user" || (p.origin === "ai" && !p.quotes.length)) return t("Tidak disebutkan");
  if (!p.origin) return t("Belum terbaca");
  return axis.kind === "country" ? t("Negara lain") : t("Di luar kategori yang ada");
}

/** One document with its categories, and a form to correct them. */
export function EvidenceDocCard({ doc, axes, onChanged }: { doc: EvidenceDoc; axes: EvidenceAxis[]; onChanged: () => void }) {
  const [editing, setEditing] = useState(false);
  const [chosen, setChosen] = useState<number[][]>([]);
  const [touched, setTouched] = useState<boolean[]>([]);
  const [error, setError] = useState<string | null>(null);
  const open = () => { setChosen(doc.places.map((p) => p.values)); setTouched(axes.map(() => false)); setError(null); setEditing(true); };
  const change = (i: number, values: number[]) => { setChosen(chosen.map((c, k) => (k === i ? values : c))); setTouched(touched.map((x, k) => x || k === i)); };

  const send = async (reset: boolean) => {
    try {
      for (const [i, axis] of axes.entries()) {
        const write = reset ? doc.places[i].origin === "user" : touched[i];
        if (write && isDesktop()) await setEvidenceEntry(doc.paperId, axis.id, reset ? null : chosen[i]);
      }
      setEditing(false);
      onChanged();
    } catch (e) {
      setError(e instanceof Error ? e.message : String(e));
    }
  };
  return (
    <li className="ev-doc">
      <strong>{doc.title}</strong>
      <span className="muted">{[doc.authors, doc.year, doc.source].filter(Boolean).join(" · ")}</span>
      {axes.map((a, i) => {
        const p = doc.places[i];
        return (
          <span key={a.id} className="ev-place">
            <span className="muted">{a.name}</span> <strong>{summary(a, p)}</strong>
            {p.origin ? <span className="muted">{` (${t(ORIGIN[p.origin])}${p.terms.length ? `: ${p.terms.join(", ")}` : ""})`}</span> : null}
            {p.quotes.map((q) => <q key={q} className="ev-quote">{q}</q>)}
          </span>
        );
      })}
      {editing ? (
        <div className="ev-edit">
          {doc.abstractText ? <p className="ev-abstract">{doc.abstractText}</p> : <p className="muted">{t("Abstrak belum tersedia.")}</p>}
          {axes.map((a, i) => (
            <fieldset key={a.id} className="ev-options">
              <legend>{a.name}</legend>
              {a.values.map((v) => (
                <label key={v.id}>
                  <input type="checkbox" checked={v.id !== null && chosen[i].includes(v.id)}
                    onChange={(e) => change(i, e.target.checked ? [...chosen[i], v.id ?? 0] : chosen[i].filter((x) => x !== v.id))} />
                  {valueName(v)}
                </label>
              ))}
              <label>
                <input type="checkbox" checked={touched[i] ? chosen[i].length === 0 : doc.places[i].origin === "user" && doc.places[i].values.length === 0} onChange={() => change(i, [])} />
                {t("Tidak disebutkan")}
              </label>
            </fieldset>
          ))}
          <div className="ev-actions">
            <button type="button" className="btn btn-primary" disabled={!touched.some(Boolean)} onClick={() => void send(false)}>{t("Simpan kategori")}</button>
            {doc.places.some((p) => p.origin === "user") ? <button type="button" className="btn" onClick={() => void send(true)}>{t("Kembali ke draf")}</button> : null}
            <button type="button" className="btn" onClick={() => setEditing(false)}>{t("Batal")}</button>
          </div>
          {error ? <p className="delete-error" role="alert">{error}</p> : null}
        </div>
      ) : <button type="button" className="btn ev-open" onClick={open}>{t("Periksa kategori")}</button>}
    </li>
  );
}
