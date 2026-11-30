import { useEffect, useRef, useState } from "react";
import { isDesktop } from "../lib/api";
import { completeMetadata, metadataPending } from "../lib/apiCollection";
import { formatInt } from "../lib/format";
import { t } from "../i18n";

/**
 * Completes missing keywords and abstracts from OpenAlex in the background whenever the
 * collection grows, so Crossref imports still feed the keyword analyses. Runs once per
 * collection size; a failed run (offline, quota) waits until the collection changes.
 */
export function useAutoMetadata(total: number, refresh: () => Promise<unknown> | void): string | null {
  const [note, setNote] = useState<string | null>(null);
  const tried = useRef<number | null>(null);

  useEffect(() => {
    if (!isDesktop() || total === 0 || tried.current === total) return;
    tried.current = total;
    let alive = true;
    void (async () => {
      try {
        if ((await metadataPending()) === 0) return;
        let gained = 0;
        for (;;) {
          if (alive) setNote(t("Melengkapi kata kunci & abstrak dari OpenAlex..."));
          const r = await completeMetadata();
          gained += r.gained;
          if (r.error || r.remaining === 0 || r.checked === 0) {
            if (alive) setNote(r.error ? t("Pelengkapan metadata tertunda: {e}", { e: r.error }) : gained ? t("{n} dokumen dilengkapi dari OpenAlex", { n: formatInt(gained) }) : null);
            break;
          }
        }
        // Refreshing keeps the collection size, so this effect does not run again.
        if (gained > 0) await refresh();
      } catch {
        if (alive) setNote(null);
      }
    })();
    return () => {
      alive = false;
    };
  }, [total]);

  return note;
}
