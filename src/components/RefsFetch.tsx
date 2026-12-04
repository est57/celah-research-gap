import { useEffect, useState } from "react";
import type { EnrichReport } from "../lib/apiCollection";
import { formatInt } from "../lib/format";
import { t } from "../i18n";

/** Wording of one reference source; every text is already translated by the caller. */
export interface RefsTexts {
  checking: string;
  allDone: string;
  waiting: (n: string) => string;
  button: string;
  duration: string;
  /** Shown under the button when it is offered, e.g. what access the source needs. */
  note?: string;
}

interface Props {
  pending: () => Promise<number>;
  complete: () => Promise<EnrichReport>;
  texts: RefsTexts;
  onDone: () => void;
  /** Leave the whole block out while nothing is waiting. */
  hideWhenDone?: boolean;
}

/** Fetches reference lists from one source for documents that have none, then reloads the analyses. */
export function RefsFetch({ pending: loadPending, complete, texts, onDone, hideWhenDone }: Props) {
  const [pending, setPending] = useState<number | null>(null);
  const [running, setRunning] = useState(false);
  const [report, setReport] = useState<EnrichReport | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    loadPending().then(setPending).catch(() => setPending(null));
  }, [loadPending]);

  if (hideWhenDone && !pending && !report) return null;

  const run = async () => {
    setRunning(true);
    setError(null);
    try {
      const r = await complete();
      setReport(r);
      setPending(r.remaining);
      if (r.gained > 0) onDone();
    } catch (e) {
      setError(e instanceof Error ? e.message : String(e));
    } finally {
      setRunning(false);
    }
  };

  return (
    <div className="text-refs">
      <span className="refs-help">
        {pending === null ? texts.checking : pending === 0 ? texts.allDone : texts.waiting(formatInt(pending))}
      </span>
      {pending ? (
        <button type="button" className="btn btn-primary" disabled={running} onClick={() => void run()}>
          {running ? t("Mengambil rujukan...") : texts.button}
        </button>
      ) : null}
      {pending && texts.note && !running ? <span className="muted refs-help">{texts.note}</span> : null}
      {running ? <span className="muted refs-help">{texts.duration}</span> : null}
      {report ? (
        <span className="refs-help" role="status">
          {t("{n} dokumen dicek, {gained} kini punya daftar rujukan.", { n: formatInt(report.checked), gained: formatInt(report.gained) })}
          {report.remaining ? ` ${t("{n} lagi menunggu; jalankan sekali lagi.", { n: formatInt(report.remaining) })}` : ""}
        </span>
      ) : null}
      {report?.error || error ? <span className="refs-error" role="alert">{report?.error ?? error}</span> : null}
    </div>
  );
}
