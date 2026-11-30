import { useEffect, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import { isDesktop } from "../lib/api";
import { formatInt } from "../lib/format";
import { t } from "../i18n";

/** Reloads the collection when automatic monitors add papers, and says so in the status bar. */
export function useWatchEvents(refresh: () => Promise<unknown> | void): string | null {
  const [note, setNote] = useState<string | null>(null);
  useEffect(() => {
    if (!isDesktop()) return;
    const stop = listen<number>("watch-new", (e) => {
      setNote(t("{n} paper baru dari pantauan otomatis", { n: formatInt(e.payload) }));
      void refresh();
    });
    return () => {
      void stop.then((off) => off());
    };
  }, [refresh]);
  return note;
}
