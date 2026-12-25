import { useEffect, useRef, useState } from "react";
import { t } from "../i18n";
import { isDesktop } from "../lib/api";
import { retractionStatus } from "../lib/apiRetractions";
import { emitDataChanged } from "../lib/dataEvents";
import { formatInt } from "../lib/format";
import { runRetractionCheck } from "../lib/retractionRun";

/**
 * Checks the collection for retracted documents in the background, once per collection
 * size. Documents checked in the last 30 days are not asked again. Stays silent unless
 * a new warning is found; a failed run waits until the collection changes.
 */
export function useAutoRetractions(total: number): string | null {
  const [note, setNote] = useState<string | null>(null);
  const tried = useRef<number | null>(null);

  useEffect(() => {
    if (!isDesktop() || total === 0 || tried.current === total) return;
    tried.current = total;
    // A newer collection size replaces this run.
    const current = () => tried.current === total;
    void (async () => {
      try {
        const before = await retractionStatus();
        if (before.pending === 0) return;
        if (current()) setNote(t("Memeriksa artikel yang ditarik di Crossref..."));
        await runRetractionCheck(false, () => undefined, () => !current());
        const after = await retractionStatus();
        const found = after.retracted + after.concern;
        const changed = found !== before.retracted + before.concern;
        if (current()) setNote(changed && found > 0 ? t("{n} dokumen ditarik atau dipertanyakan; lihat Kualitas metadata", { n: formatInt(found) }) : null);
        if (changed) emitDataChanged();
      } catch {
        if (current()) setNote(null);
      }
    })();
  }, [total]);

  return note;
}
