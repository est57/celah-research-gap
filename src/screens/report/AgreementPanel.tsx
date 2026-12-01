import { useEffect, useState } from "react";
import { isDesktop } from "../../lib/api";
import { agreementDecide, agreementStart, agreementState, type Agreement, type AgreementState } from "../../lib/apiAudit";
import { formatDecimal, formatInt } from "../../lib/format";
import { t, tk } from "../../i18n";

const sample = import.meta.env.DEV ? () => import("../../dev/sampleAudit").then((m) => m.SAMPLE_AGREEMENT) : null;
const STRENGTH = { poor: tk("buruk"), slight: tk("sangat lemah"), fair: tk("cukup"), moderate: tk("sedang"), substantial: tk("kuat"), "almost perfect": tk("hampir sempurna") } as const;
const SIZES = [30, 50, 100];

function Result({ a }: { a: Agreement }) {
  return (
    <div className="agree-result">
      <p><strong>{t("Cohen's kappa {k}", { k: formatDecimal(a.kappa, 2) })}</strong> · {t("kategori {s}", { s: t(STRENGTH[a.strength]) })} · {t("kesepakatan {p}% dari {n} dokumen", { p: formatDecimal(a.observed * 100, 0), n: formatInt(a.n) })}</p>
      <table className="agree-table">
        <thead><tr><th /><th>{t("Peneliti: masuk")}</th><th>{t("Peneliti: keluar")}</th></tr></thead>
        <tbody>
          <tr><th>{t("AI: masuk")}</th><td>{a.table[0][0]}</td><td>{a.table[0][1]}</td></tr>
          <tr><th>{t("AI: keluar")}</th><td>{a.table[1][0]}</td><td>{a.table[1][1]}</td></tr>
        </tbody>
      </table>
    </div>
  );
}

/** Blind re-screening of a random sample, compared with the AI suggestions. */
export function AgreementPanel({ onChange }: { onChange: () => void }) {
  const [s, setS] = useState<AgreementState | null>(null);
  const [size, setSize] = useState(50);
  const [error, setError] = useState<string | null>(null);
  const desktop = isDesktop();
  useEffect(() => {
    (desktop ? agreementState() : (sample?.() ?? Promise.resolve(null))).then(setS).catch(() => undefined);
  }, [desktop]);
  const run = (task: () => Promise<AgreementState>) => {
    setError(null);
    task().then((next) => { setS(next); onChange(); }).catch((e: unknown) => setError(e instanceof Error ? e.message : String(e)));
  };
  const doc = s?.next;
  return (
    <section className="pnl">
      <div className="ph">{t("Uji kesepakatan peneliti dan AI")}<span className="ph-aside">{s ? t("{d} dari {n} dinilai", { d: formatInt(s.decided), n: formatInt(s.sampled) }) : ""}</span></div>
      <div className="ai-screen-body">
        <p className="muted ai-screen-note">{t("Celah memilih dokumen secara acak dari yang sudah memiliki saran AI. Nilai setiap dokumen tanpa melihat saran tersebut. Hasilnya dibandingkan dengan saran AI menggunakan Cohen's kappa, yang lazim dilaporkan dalam tinjauan sistematis. Penilaian di sini tidak mengubah keputusan skrining Anda.")}</p>
        <div className="topic-draft-bar">
          <label className="muted">{t("Ukuran sampel")}{" "}
            <select className="input" value={size} onChange={(e) => setSize(Number(e.target.value))}>{SIZES.map((n) => <option key={n} value={n}>{n}</option>)}</select>
          </label>
          <button type="button" className="btn" disabled={!desktop || !s?.available} onClick={() => run(() => agreementStart(size))}>
            {s?.sampled ? t("Ambil sampel baru") : t("Mulai uji kesepakatan")}
          </button>
          {s && !s.available ? <span className="muted">{t("Belum ada saran AI. Jalankan saran AI di Koleksi > Skrining terlebih dahulu.")}</span> : null}
        </div>
        {doc ? (
          <article className="agree-doc">
            <strong>{doc.title}</strong>
            <span className="muted">{doc.year ?? t("t.t.")}</span>
            <p>{doc.abstractText ?? t("Tanpa abstrak. Putuskan berdasarkan judul atau buka dokumennya.")}</p>
            <div className="topic-draft-bar">
              <button type="button" className="btn btn-primary" onClick={() => run(() => agreementDecide(doc.paperId, "include"))}>{t("Masuk")}</button>
              <button type="button" className="btn" onClick={() => run(() => agreementDecide(doc.paperId, "exclude"))}>{t("Keluar")}</button>
            </div>
          </article>
        ) : null}
        {s?.result ? <Result a={s.result} /> : null}
        {s && s.unsure > 0 ? <p className="muted deep-note">{t("{n} dokumen yang dinilai AI sebagai ragu tidak dihitung dalam kappa.", { n: formatInt(s.unsure) })}</p> : null}
        {error ? <p className="refs-error" role="alert">{error}</p> : null}
      </div>
    </section>
  );
}
