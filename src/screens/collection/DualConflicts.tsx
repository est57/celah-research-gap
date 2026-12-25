import { t } from "../../i18n";
import type { DualConflict } from "../../lib/apiDual";
import { REASON_LABEL, type Decision, type Reason } from "../../lib/screeningTypes";

function Side({ who, decision, reason, note }: { who: string; decision: Decision; reason: Reason | ""; note: string }) {
  const why = [reason ? t(REASON_LABEL[reason]) : "", note].filter(Boolean).join(" · ");
  return (
    <span className="dual-side">
      <span className="muted">{who}</span>
      <span className="scr-badge" data-decision={decision}>{decision === "include" ? t("Masuk") : t("Keluar")}</span>
      {why ? <span className="muted">{why}</span> : null}
    </span>
  );
}

interface Props {
  items: DualConflict[];
  busy: boolean;
  onResolve: (paperId: number, decision: Decision) => void;
}

/** Documents the two researchers decided differently, each waiting for a final decision. */
export function DualConflicts({ items, busy, onResolve }: Props) {
  return (
    <ul className="dual-list">
      {items.map((c) => (
        <li key={c.paperId} className="agree-doc">
          <strong>{c.title}</strong>
          <span className="muted">{c.year ?? t("t.t.")}</span>
          <div className="dual-sides">
            <Side who={t("Anda")} decision={c.first} reason={c.firstReason} note={c.firstNote} />
            <Side who={t("Rekan")} decision={c.second} reason={c.secondReason} note={c.secondNote} />
          </div>
          <details>
            <summary>{t("Abstrak")}</summary>
            <p>{c.abstractText ?? t("Tanpa abstrak. Putuskan berdasarkan judul atau buka dokumennya.")}</p>
          </details>
          <div className="topic-draft-bar">
            <span className="muted">{t("Keputusan akhir")}</span>
            <button type="button" className="btn" disabled={busy} onClick={() => onResolve(c.paperId, "include")}>{t("Masuk")}</button>
            <button type="button" className="btn" disabled={busy} onClick={() => onResolve(c.paperId, "exclude")}>{t("Keluar")}</button>
          </div>
        </li>
      ))}
    </ul>
  );
}
