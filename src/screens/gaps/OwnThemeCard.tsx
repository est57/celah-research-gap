import { useState } from "react";
import { t } from "../../i18n";
import { formatInt, formatPct } from "../../lib/format";
import type { ThemeFit } from "../../lib/ownThemeTypes";

interface Props {
  theme: ThemeFit;
  /** Share of the collection that contains the theme's terms. */
  share: string;
  onGap: (keyword: string) => void;
  onRemove: () => void;
}

/** One own theme: its terms, how much of the collection it touches, and weak links to main keywords. */
export function OwnThemeCard({ theme: th, share, onGap, onRemove }: Props) {
  const [confirm, setConfirm] = useState(false);
  return (
    <article className="own-card">
      <div className="own-head">
        <strong>{th.name}</strong>
        <span className="muted">{t("{n} dokumen diunggah", { n: formatInt(th.documents) })}</span>
      </div>
      <div className="own-terms">
        {th.terms.map((x) => (
          <span key={x.term} className="own-term" title={t("{own} di file Anda, {coll} di koleksi", { own: formatInt(x.own), coll: formatInt(x.collection) })}>
            {x.term} <span className="num muted">{formatInt(x.collection)}</span>
          </span>
        ))}
      </div>
      <p className="muted own-stat">
        {t("Muncul di {n} dokumen koleksi ({share}); {recent} di antaranya terbit dalam tiga tahun terakhir.", {
          n: formatInt(th.collectionDocs), share, recent: formatPct(Math.round(th.recentShare * 1000), 1000),
        })}
      </p>
      {th.links.length ? (
        <>
          <span className="own-sub">{t("Kata kunci utama koleksi yang jarang bertemu tema ini")}</span>
          <ul className="own-links">
            {th.links.map((l) => (
              <li key={l.keyword}>
                <span className="own-link-text">
                  <strong>{l.keyword}</strong>
                  <span className="muted">{t("bersama {n} dokumen, diharapkan sekitar {e}", { n: formatInt(l.together), e: formatInt(Math.round(l.expected)) })}</span>
                </span>
                <button type="button" className="btn" onClick={() => onGap(l.keyword)}>{t("Jadikan kandidat celah")}</button>
              </li>
            ))}
          </ul>
        </>
      ) : null}
      <div className="own-foot">
        {confirm ? (
          <>
            <span className="muted">{t("Hapus tema ini? Koleksi tidak berubah.")}</span>
            <button type="button" className="btn" onClick={() => setConfirm(false)}>{t("Batal")}</button>
            <button type="button" className="btn btn-danger" onClick={onRemove}>{t("Hapus")}</button>
          </>
        ) : <button type="button" className="btn" onClick={() => setConfirm(true)}>{t("Hapus tema")}</button>}
      </div>
    </article>
  );
}
