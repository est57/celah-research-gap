import { useEffect, useState } from "react";
import { t } from "../../i18n";
import { call, isDesktop } from "../../lib/api";
import { countryName } from "../../lib/countryNames";
import { formatInt } from "../../lib/format";

interface Person {
  key: string;
  label: string;
  matching: number;
  recent: number;
  citations: number;
  lastYear: number | null;
  country: string | null;
}

interface Result {
  documents: number;
  people: Person[];
}

const SAMPLE: Result = {
  documents: 41,
  people: [
    { key: "rahman m", label: "Rahman M", matching: 9, recent: 4, citations: 212, lastYear: 2025, country: "BD" },
    { key: "chen l", label: "Chen L", matching: 7, recent: 3, citations: 180, lastYear: 2025, country: "CN" },
    { key: "okafor c", label: "Okafor C", matching: 5, recent: 2, citations: 96, lastYear: 2024, country: "NG" },
  ],
};

/** Authors in the collection who publish on this gap's terms, loaded when asked for. */
export function Collaborators({ gapKey }: { gapKey: string }) {
  const [data, setData] = useState<Result | null>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  useEffect(() => (setData(null), setError(null)), [gapKey]);

  const load = async () => {
    if (!isDesktop()) return setData(import.meta.env.DEV ? SAMPLE : null);
    setBusy(true);
    try {
      setData(await call<Result>("gap_collaborators", { key: gapKey }));
      setError(null);
    } catch (e) {
      setError(e instanceof Error ? e.message : String(e));
    } finally {
      setBusy(false);
    }
  };

  return (
    <section className="gap-section">
      <h2>{t("Calon kolaborator")}</h2>
      {!data ? (
        <div className="about-actions">
          <span className="muted">{t("Peneliti di koleksi yang paling banyak menulis tentang topik celah ini.")}</span>
          <button type="button" className="btn" disabled={busy} onClick={() => void load()}>{busy ? t("Menghitung...") : t("Tampilkan peneliti")}</button>
        </div>
      ) : data.people.length === 0 ? (
        <p className="muted">{t("Belum ada penulis yang tercatat pada dokumen topik ini.")}</p>
      ) : (
        <>
          <p className="muted collab-note">{t("Dari {n} dokumen yang memuat istilah celah ini. Terbaru berarti terbit dalam tiga tahun terakhir koleksi.", { n: formatInt(data.documents) })}</p>
          <ol className="collab-list">
            {data.people.map((p) => (
              <li key={p.key}>
                <strong>{p.label}</strong>
                <span className="muted">
                  {t("{n} dokumen · {recent} terbaru · {cites} sitasi", { n: formatInt(p.matching), recent: formatInt(p.recent), cites: formatInt(p.citations) })}
                  {p.country ? ` · ${countryName(p.country)}` : ""}
                  {p.lastYear ? ` · ${t("aktif hingga {year}", { year: p.lastYear })}` : ""}
                </span>
              </li>
            ))}
          </ol>
        </>
      )}
      {error ? <p className="refs-error" role="alert">{error}</p> : null}
    </section>
  );
}
