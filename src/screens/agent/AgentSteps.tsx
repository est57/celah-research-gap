import type { AgentPending, AgentStep } from "../../lib/apiAgent";
import { t, tk } from "../../i18n";

const STATUS = { running: tk("Berjalan"), done: tk("Selesai"), error: tk("Gagal"), waiting: tk("Menunggu"), declined: tk("Ditolak") } as const;

/** Readable arguments of a step waiting for approval. */
function args(p: AgentPending): string[] {
  const a = p.arguments;
  if (p.tool === "search_literature") {
    const sources = Array.isArray(a.sources) ? (a.sources as string[]).join(", ") : "";
    return [t("Kueri: {q}", { q: String(a.query ?? "") }), t("Tahun: {from} sampai {to}", { from: String(a.year_from ?? ""), to: String(a.year_to ?? "") }), t("Sumber: {list}", { list: sources })];
  }
  if (p.tool === "screening_suggestions") return [t("Kriteria: {c}", { c: String(a.criteria ?? "") })];
  return [JSON.stringify(a)];
}

interface Props {
  steps: AgentStep[];
  pending: AgentPending | null;
  busy: boolean;
  onDecide: (approve: boolean) => void;
}

/** What the assistant did, step by step, and the action waiting for approval. */
export function AgentSteps({ steps, pending, busy, onDecide }: Props) {
  return (
    <ol className="agent-steps">
      {steps.map((s, i) => (
        <li key={i} data-status={s.status}>
          <span className="agent-step-label">{s.label}</span>
          <span className="agent-step-status">{t(STATUS[s.status])}</span>
          {s.summary ? <span className="muted agent-step-summary">{s.summary}</span> : null}
        </li>
      ))}
      {pending ? (
        <li data-status="waiting" className="agent-pending">
          <span className="agent-step-label">{pending.label}</span>
          <span className="agent-step-status">{t("Perlu persetujuan Anda")}</span>
          <ul className="agent-args">{args(pending).map((x) => <li key={x}>{x}</li>)}</ul>
          <span className="muted agent-step-summary">{t("Langkah ini mengubah data koleksi, sehingga asisten menunggu persetujuan Anda.")}</span>
          <div className="topic-draft-bar">
            <button type="button" className="btn btn-primary" disabled={busy} onClick={() => onDecide(true)}>{t("Setujui")}</button>
            <button type="button" className="btn" disabled={busy} onClick={() => onDecide(false)}>{t("Tolak")}</button>
          </div>
        </li>
      ) : null}
    </ol>
  );
}
