import { useEffect, useState } from "react";
import { t } from "../../i18n";
import { call, isDesktop } from "../../lib/api";
import { formatInt } from "../../lib/format";

interface Report {
  checked: number;
  updated: number;
  remaining: number;
  error: string | null;
}

/** Replaces author initials ("Liu, X.") with full names from OpenAlex, matched by DOI. */
export function FullNamesPanel({ onChanged }: { onChanged: () => void }) {
  const [pending, setPending] = useState<number | null>(null);
  const [busy, setBusy] = useState(false);
  const [note, setNote] = useState<{ text: string; error: boolean } | null>(null);
  const desktop = isDesktop();
  useEffect(() => {
    if (desktop) call<number>("author_names_pending").then(setPending).catch(() => setPending(null));
    else if (import.meta.env.DEV) setPending(1840);
  }, [desktop]);
  if (pending === 0 && !note) return null;

  const run = async () => {
    if (!desktop) return setNote({ text: t("Pratinjau browser: pencarian hanya berjalan di aplikasi desktop."), error: true });
    setBusy(true);
    setNote(null);
    try {
      const r = await call<Report>("complete_author_names");
      setPending(r.remaining);
      setNote({ text: r.error ?? t("{checked} dokumen diperiksa, {updated} nama diganti dengan nama lengkap. Sisa {remaining} dokumen.", {
        checked: formatInt(r.checked), updated: formatInt(r.updated), remaining: formatInt(r.remaining),
      }), error: Boolean(r.error) });
      if (r.updated > 0) onChanged();
    } catch (e) {
      setNote({ text: e instanceof Error ? e.message : String(e), error: true });
    } finally {
      setBusy(false);
    }
  };

  return (
    <section className="pnl">
      <div className="ph">{t("Nama lengkap penulis")}</div>
      <div className="sjr-body">
        <p className="muted sjr-note">
          {t("Ekspor BibTeX dan RIS dari Scopus hanya memuat inisial (\"Liu, X.\"). Celah dapat mengganti inisial dengan nama lengkap dari OpenAlex untuk dokumen yang punya DOI. Untuk impor berikutnya, ekspor CSV Scopus sudah membawa nama lengkap.")}
        </p>
        <div className="sjr-actions">
          <button type="button" className="btn" disabled={busy || pending === 0} onClick={() => void run()}>
            {busy ? t("Mencari...") : t("Lengkapi nama dari OpenAlex (500 dokumen per kali)")}
          </button>
          {pending !== null ? <span className="muted">{t("{n} dokumen masih memakai inisial", { n: formatInt(pending) })}</span> : null}
          {note ? <span className={note.error ? "refs-error" : "muted"} role="status">{note.text}</span> : null}
        </div>
      </div>
    </section>
  );
}
