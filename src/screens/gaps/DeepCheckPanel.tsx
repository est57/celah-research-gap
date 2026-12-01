import { useEffect, useState } from "react";
import { isDesktop } from "../../lib/api";
import { deepCheckGap, getDeepCheck, type DeepCheck } from "../../lib/apiDeep";
import { formatDecimal, formatInt } from "../../lib/format";
import { t, tk } from "../../i18n";

const VERDICT = { open: tk("Masih terbuka"), partly: tk("Sebagian terjawab"), answered: tk("Sudah terjawab") } as const;
const SOURCE = { fulltext: tk("Teks lengkap"), recent: tk("Paper terbaru"), collection: tk("Koleksi") } as const;

/** Text evidence for and against a gap, and how feasible it is to research. */
export function DeepCheckPanel({ gapKey }: { gapKey: string }) {
  const [data, setData] = useState<DeepCheck | null>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const desktop = isDesktop();
  useEffect(() => {
    setData(null);
    setError(null);
    if (desktop) getDeepCheck(gapKey).then(setData).catch(() => undefined);
  }, [gapKey, desktop]);

  const run = async () => {
    setBusy(true);
    setError(null);
    try {
      setData(await deepCheckGap(gapKey));
    } catch (e) {
      setError(e instanceof Error ? e.message : String(e));
    } finally {
      setBusy(false);
    }
  };
  return (
    <section className="gap-section deep-check">
      <h2>{t("Uji mendalam: bukti teks dan kelayakan")}</h2>
      <div className="topic-draft-bar">
        <button type="button" className="btn btn-primary" disabled={!desktop || busy} onClick={() => void run()}>
          {busy ? t("Memeriksa teks...") : data ? t("Uji ulang") : t("Jalankan uji mendalam (AI)")}
        </button>
        {error ? <span className="refs-error" role="alert">{error}</span> : null}
      </div>
      {data ? (
        <>
          <p className="deep-verdict" data-verdict={data.verdict}><strong>{t(VERDICT[data.verdict])}.</strong> {data.summary}</p>
          <div className="deep-feas">
            <strong>{t("Kelayakan {s}", { s: formatDecimal(data.feasibility, 2) })}</strong>
            {data.parts.map((p) => (
              <div key={p.label} className="score-part">
                <div className="score-row"><span>{p.label}</span><span className="score-track"><span style={{ width: `${p.value * 100}%` }} /></span><span className="num">{formatDecimal(p.value, 2)}</span></div>
                <span className="muted score-why">{p.why}</span>
              </div>
            ))}
          </div>
          {data.methods.length ? <p className="deep-list"><span className="muted">{t("Metode yang dipakai")}</span> {data.methods.map((m) => <span key={m} className="own-term">{m}</span>)}</p> : null}
          {data.datasets.length ? <p className="deep-list"><span className="muted">{t("Dataset disebut")}</span> {data.datasets.map((d) => <span key={d} className="own-term" data-public={data.publicDatasets.includes(d)}>{d}</span>)}</p> : null}
          {data.evidence.length === 0 ? <p className="muted deep-note">{t("Tidak ada kutipan yang lolos verifikasi. AI tidak menemukan kalimat yang secara jelas mendukung atau membantah celah ini, atau kutipannya tidak sesuai dengan teks asli. Gunakan ringkasan di atas sebagai indikasi awal.")}</p> : null}
          <ul className="deep-evidence">
            {data.evidence.map((e, i) => (
              <li key={i} data-stance={e.stance}>
                <span className="role-pill">{e.stance === "supports" ? t("Mendukung celah") : t("Membantah celah")}</span>
                <q>{e.quote}</q>
                <span className="muted">{t(SOURCE[e.source])} · {e.title}{e.year ? ` (${e.year})` : ""}</span>
              </li>
            ))}
          </ul>
          <p className="muted deep-note">
            {data.fulltextUsed ? t("Termasuk potongan teks lengkap dari Semantic Scholar.") : t("Teks lengkap tidak digunakan. Tambahkan kunci API Semantic Scholar di Pengaturan agar Celah dapat membaca cuplikan isi paper.")}
            {" "}{t("{n} paper dalam 12 bulan terakhir memuat semua istilah celah ini. Kutipan yang tidak ditemukan di teks aslinya tidak ditampilkan.", { n: formatInt(data.recentMatching) })}
          </p>
        </>
      ) : null}
    </section>
  );
}
