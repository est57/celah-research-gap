import { useEffect, useState } from "react";
import { isDesktop } from "../lib/api";
import { completeMetadata, completeReferences, metadataPending, metadataQuality, referencesPending, type EnrichReport } from "../lib/apiCollection";
import { emitDataChanged } from "../lib/dataEvents";
import { formatInt } from "../lib/format";
import { t, tk } from "../i18n";

export type Need = "conceptual" | "explicit" | "intellectual" | "historiograph";

/** What each analysis reads, and how the missing part can be completed. */
const WHAT: Record<Need, { field: string; fix: "metadata" | "references" }> = {
  conceptual: { field: tk("kata kunci"), fix: "metadata" },
  explicit: { field: tk("abstrak"), fix: "metadata" },
  intellectual: { field: tk("daftar referensi"), fix: "references" },
  historiograph: { field: tk("daftar rujukan"), fix: "references" },
};

/**
 * Explains an empty analysis with numbers ("12 of 196 documents have keywords") and
 * offers the one action that can fill the gap, so a blank screen is never a dead end.
 */
export function DataGap({ need }: { need: Need }) {
  const [counts, setCounts] = useState<{ usable: number; total: number } | null>(null);
  const [pending, setPending] = useState(0);
  const [busy, setBusy] = useState(false);
  const [result, setResult] = useState<EnrichReport | null>(null);
  const [error, setError] = useState<string | null>(null);
  const { field, fix } = WHAT[need];

  useEffect(() => {
    if (!isDesktop()) return;
    metadataQuality().then((q) => {
      const i = q.analyses.findIndex((a) => a.key === need);
      if (i >= 0) setCounts({ usable: q.origins.reduce((s, o) => s + o.usable[i], 0), total: q.total });
    }).catch(() => undefined);
    (fix === "metadata" ? metadataPending() : referencesPending()).then(setPending).catch(() => undefined);
  }, [need, fix]);

  if (!isDesktop() || !counts) return null;
  const partial = counts.usable < counts.total;
  const hint = partial ? <span className="muted">{t("Dokumen lainnya tidak memiliki DOI atau sudah pernah diperiksa di OpenAlex. Untuk metadata yang lebih lengkap, impor ekspor dari Scopus atau Web of Science.")}</span> : null;
  const run = async () => {
    setBusy(true);
    setError(null);
    try {
      const r = await (fix === "metadata" ? completeMetadata() : completeReferences());
      setResult(r);
      setPending(r.remaining);
      if (r.gained > 0) emitDataChanged();
    } catch (e) {
      setError(e instanceof Error ? e.message : String(e));
    } finally {
      setBusy(false);
    }
  };
  const action = pending > 0 ? (
    <button type="button" className="btn btn-primary" disabled={busy} onClick={() => void run()}>
      {busy ? t("Mengambil data...") : t("Lengkapi {n} dokumen dari OpenAlex", { n: formatInt(pending) })}
    </button>
  ) : hint;
  return (
    <span className="data-gap">
      <span>{t("{n} dari {total} dokumen di koleksi memiliki {field}.", { n: formatInt(counts.usable), total: formatInt(counts.total), field: t(field) })}</span>
      {action}
      {result ? <span className="muted" role="status">{t("{checked} dokumen diperiksa, {gained} di antaranya berhasil dilengkapi.", { checked: formatInt(result.checked), gained: formatInt(result.gained) })}</span> : null}
      {result?.error || error ? <span className="refs-error" role="alert">{result?.error ?? error}</span> : null}
    </span>
  );
}
