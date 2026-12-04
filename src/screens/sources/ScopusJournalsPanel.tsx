import { useState } from "react";
import { isDesktop } from "../../lib/api";
import type { EnrichReport } from "../../lib/apiCollection";
import { completeScopusJournals } from "../../lib/apiJournal";
import { formatInt } from "../../lib/format";
import type { ScopusJournalStatus } from "../../lib/quartileTypes";
import { t } from "../../i18n";

/** Journal metrics from the Scopus Serial Title API, as a complement to the SJR list. */
export function ScopusJournalsPanel({ status, onChanged }: { status: ScopusJournalStatus; onChanged: () => void }) {
  const [busy, setBusy] = useState(false);
  const [report, setReport] = useState<EnrichReport | null>(null);
  const [error, setError] = useState<string | null>(null);
  const desktop = isDesktop();

  const run = async () => {
    setBusy(true);
    setError(null);
    try {
      const r = await completeScopusJournals();
      setReport(r);
      if (r.checked > 0) onChanged();
    } catch (e) {
      setError(e instanceof Error ? e.message : String(e));
    } finally {
      setBusy(false);
    }
  };

  return (
    <section className="pnl">
      <div className="ph">
        {t("Metrik jurnal dari Scopus")}
        <span className="ph-aside">
          {status.journals ? t("{n} jurnal", { n: formatInt(status.journals) }) : t("belum diambil")}
        </span>
      </div>
      <div className="sjr-body">
        <p className="sjr-note">
          {t("CiteScore, SNIP, SJR, dan bidang ilmu setiap jurnal diambil langsung dari Scopus berdasarkan ISSN. Bila jurnal tidak ditemukan di data SJR, kuartil diisi dari persentil CiteScore terbaik jurnal tersebut.")}
        </p>
        <div className="sjr-actions">
          {status.pending > 0 ? (
            <button type="button" className="btn btn-primary" disabled={busy || !desktop} onClick={() => void run()}>
              {busy ? t("Mengambil metrik...") : t("Ambil metrik {n} jurnal dari Scopus", { n: formatInt(status.pending) })}
            </button>
          ) : (
            <span className="muted">{t("Semua jurnal ber-ISSN di koleksi sudah dicek ke Scopus.")}</span>
          )}
          {busy ? <span className="muted">{t("Sekitar 1 menit per 200 jurnal. Bisa dijalankan lagi untuk sisanya.")}</span> : null}
          {report ? (
            <span className="muted" role="status">
              {t("{n} jurnal dicek, {gained} ditemukan di Scopus.", { n: formatInt(report.checked), gained: formatInt(report.gained) })}
              {report.remaining ? ` ${t("{n} lagi menunggu; jalankan sekali lagi.", { n: formatInt(report.remaining) })}` : ""}
            </span>
          ) : null}
          {report?.error || error ? <span className="refs-error" role="alert">{report?.error ?? error}</span> : null}
        </div>
        {!desktop ? <p className="muted sjr-note">{t("Pengambilan metrik dari Scopus hanya berjalan di aplikasi desktop.")}</p> : null}
        <p className="muted sjr-note">
          {t("Memerlukan kunci API Elsevier di Pengaturan. Kuartil CiteScore dihitung Scopus dari sitasi empat tahun, sehingga dapat berbeda dari kuartil SJR. Kolom Dasar menunjukkan asal kuartil setiap sumber.")}
        </p>
      </div>
    </section>
  );
}
