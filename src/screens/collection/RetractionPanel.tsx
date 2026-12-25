import { useEffect, useState } from "react";
import { NoticeButton } from "../../components/NoticeButton";
import { RetractionBadge } from "../../components/RetractionBadge";
import { useDesktopData } from "../../hooks/useDesktopData";
import { t } from "../../i18n";
import { isDesktop } from "../../lib/api";
import { retractionStatus } from "../../lib/apiRetractions";
import { emitDataChanged } from "../../lib/dataEvents";
import { formatInt } from "../../lib/format";
import { runRetractionCheck } from "../../lib/retractionRun";

// The DEV check sits on the import itself so production builds drop the sample module entirely.
const sample = import.meta.env.DEV ? () => import("../../dev/sampleRetractions").then((m) => m.SAMPLE_RETRACTIONS) : null;

/** How often the panel follows a check running in the background. */
const FOLLOW_MS = 5_000;

/** Retracted documents in the collection, and checking them again. */
export function RetractionPanel({ version }: { version: number }) {
  const [runs, setRuns] = useState(0);
  const [busy, setBusy] = useState(false);
  const [note, setNote] = useState<string | null>(null);
  const [failed, setFailed] = useState<string | null>(null);
  const { data, error } = useDesktopData(retractionStatus, sample, `${version}:${runs}`);

  const waiting = !busy && (data?.pending ?? 0) > 0;
  useEffect(() => {
    if (!waiting) return;
    const timer = setInterval(() => setRuns((n) => n + 1), FOLLOW_MS);
    return () => clearInterval(timer);
  }, [waiting]);

  const check = async () => {
    setBusy(true);
    setFailed(null);
    setNote(t("Memeriksa artikel yang ditarik di Crossref..."));
    try {
      // With documents still waiting, only those are asked; otherwise everything is checked again.
      setFailed(await runRetractionCheck(data?.pending === 0, (n) => setNote(t("Memeriksa, tersisa {n} dokumen...", { n: formatInt(n) }))));
    } catch (e) {
      setFailed(e instanceof Error ? e.message : String(e));
    } finally {
      setBusy(false);
      setNote(null);
      setRuns((n) => n + 1);
      emitDataChanged();
    }
  };

  const found = data ? data.retracted + data.concern : 0;
  return (
    <section className="pnl retract-panel">
      <div className="ph">
        {t("Artikel yang ditarik")}
        <button type="button" className="btn retract-check" disabled={busy || !data || !isDesktop()} onClick={() => void check()}>
          {data?.pending === 0 ? t("Periksa ulang") : t("Periksa sekarang")}
        </button>
      </div>
      <div className="retract-body">
        {error ? <span className="refs-error" role="alert">{error}</span> : null}
        {data ? (
          <p>
            {found > 0
              ? t("{r} dokumen ditarik dan {c} dokumen dipertanyakan penerbitnya. Periksa pemberitahuannya sebelum mengutip.", { r: formatInt(data.retracted), c: formatInt(data.concern) })
              : data.checked > 0 ? t("Tidak ada pemberitahuan penarikan pada dokumen yang diperiksa.") : t("Koleksi ini belum diperiksa.")}
          </p>
        ) : null}
        {data?.flagged.length ? (
          <ul className="retract-list">
            {data.flagged.map((d) => (
              <li key={d.id}>
                <RetractionBadge status={d.status} />
                <span className="retract-doc">
                  <span>{d.title}</span>
                  <span className="muted">{[d.authors, d.year, d.noticedOn ? t("pemberitahuan {date}", { date: d.noticedOn }) : null].filter(Boolean).join(" · ")}</span>
                </span>
                {d.hasNotice ? <NoticeButton id={d.id} /> : null}
              </li>
            ))}
          </ul>
        ) : null}
        {data ? (
          <p className="muted">
            {t("{checked} dari {total} dokumen diperiksa melalui Crossref, termasuk data Retraction Watch.", { checked: formatInt(data.checked), total: formatInt(data.total) })}{" "}
            {data.lastChecked ? t("Pemeriksaan terakhir: {date}.", { date: data.lastChecked }) : null}{" "}
            {data.pending > 0 ? t("{n} dokumen belum diperiksa.", { n: formatInt(data.pending) }) : null}{" "}
            {data.checked + data.pending < data.total ? t("Dokumen tanpa DOI atau yang tidak terdaftar di Crossref tidak dapat diperiksa.") : null}
          </p>
        ) : null}
        {busy && note ? <span className="muted" role="status">{note}</span> : null}
        {failed ? <span className="refs-error" role="alert">{t("Pemeriksaan terhenti: {e}", { e: failed })}</span> : null}
      </div>
    </section>
  );
}
