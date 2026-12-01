import { useEffect, useState } from "react";
import { isDesktop } from "../../lib/api";
import { findConflicts, topicConflicts, type ConflictView } from "../../lib/apiDeep";
import { formatInt } from "../../lib/format";
import { t } from "../../i18n";

/** Pairs of papers in a topic that reach opposite conclusions: often the strongest gaps. */
export function ConflictsPanel({ k, topic, title }: { k: number; topic: number; title: string }) {
  const [items, setItems] = useState<ConflictView[] | null>(null);
  const [busy, setBusy] = useState(false);
  const [note, setNote] = useState<string | null>(null);
  const desktop = isDesktop();
  useEffect(() => {
    if (desktop) topicConflicts(title).then((l) => setItems(l.length ? l : null)).catch(() => undefined);
  }, [desktop, title]);

  const run = async () => {
    setBusy(true);
    setNote(null);
    try {
      const found = await findConflicts(k, topic, title);
      setItems(found);
      if (!found.length) setNote(t("Tidak ditemukan klaim yang bertentangan di abstrak topik ini."));
    } catch (e) {
      setNote(e instanceof Error ? e.message : String(e));
    } finally {
      setBusy(false);
    }
  };
  return (
    <div className="topic-draft">
      <div className="topic-draft-bar">
        <button type="button" className="btn" disabled={!desktop || busy} onClick={() => void run()}>
          {busy ? t("Membandingkan klaim...") : t("Cari kontradiksi antar-paper")}
        </button>
        {items?.length ? <span className="muted">{t("{n} pasangan temuan yang bertentangan", { n: formatInt(items.length) })}</span> : null}
        {note ? <span className="muted" role="status">{note}</span> : null}
      </div>
      {items?.length ? (
        <ul className="conflict-list">
          {items.map((c, i) => (
            <li key={i}>
              <strong>{c.about}</strong>
              <span>{c.claimA} <span className="muted">({c.citeA})</span></span>
              <span className="conflict-vs muted">{t("bertentangan dengan")}</span>
              <span>{c.claimB} <span className="muted">({c.citeB})</span></span>
            </li>
          ))}
        </ul>
      ) : null}
    </div>
  );
}
