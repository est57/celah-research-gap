import { useEffect, useState } from "react";
import { isDesktop } from "../../lib/api";
import { aiScreenSuggest, screeningCriteria } from "../../lib/apiAi";
import { formatInt } from "../../lib/format";
import { t } from "../../i18n";

/**
 * Inclusion criteria and the button that asks OpenAI for Include/Exclude suggestions.
 * Suggestions appear on each card; the researcher still makes every decision.
 */
export function AiScreenPanel({ onDone }: { onDone: () => void }) {
  const [criteria, setCriteria] = useState("");
  const [remaining, setRemaining] = useState<number | null>(null);
  const [busy, setBusy] = useState(false);
  const [note, setNote] = useState<{ text: string; error: boolean } | null>(null);
  const desktop = isDesktop();

  useEffect(() => {
    if (!desktop) return;
    screeningCriteria().then(([c, n]) => (setCriteria(c), setRemaining(n))).catch(() => undefined);
  }, [desktop]);

  const run = async () => {
    setBusy(true);
    setNote(null);
    try {
      const r = await aiScreenSuggest(criteria);
      setRemaining(r.remaining);
      setNote(r.error ? { text: r.error, error: true } : { text: t("{n} saran baru ditambahkan. {left} dokumen belum memiliki saran.", { n: formatInt(r.suggested), left: formatInt(r.remaining) }), error: false });
      if (r.suggested > 0) onDone();
    } catch (e) {
      setNote({ text: e instanceof Error ? e.message : String(e), error: true });
    } finally {
      setBusy(false);
    }
  };

  return (
    <section className="pnl ai-screen">
      <div className="ph">{t("Saran AI")}<span className="ph-aside">{remaining !== null ? t("{n} dokumen belum memiliki saran", { n: formatInt(remaining) }) : ""}</span></div>
      <div className="ai-screen-body">
        <label htmlFor="ai-criteria" className="muted">{t("Kriteria inklusi dan eksklusi")}</label>
        <textarea id="ai-criteria" className="input" rows={6} maxLength={3000} value={criteria} onChange={(e) => setCriteria(e.target.value)}
          placeholder={t("mis. Masuk: studi deteksi TB dari suara batuk atau citra. Keluar: kebijakan, tinjauan naratif, data genomik.")} />
        <div className="about-actions">
          <button type="button" className="btn btn-primary" disabled={busy || !desktop || criteria.trim().length < 10} onClick={() => void run()}>
            {busy ? t("Meminta saran...") : t("Minta saran untuk 50 dokumen berikutnya")}
          </button>
          {note ? <span className={note.error ? "refs-error" : "muted"} role="status">{note.text}</span> : null}
        </div>
        <p className="muted ai-screen-note">
          {t("Judul dan abstrak dikirim ke penyedia AI yang dipilih di Pengaturan, menggunakan kunci API Anda. Saran AI hanya bersifat membantu, dan keputusan Masuk atau Keluar tetap ditentukan oleh Anda. Saran sebelumnya dihapus jika kriteria diubah.")}
        </p>
      </div>
    </section>
  );
}
