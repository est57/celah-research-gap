import { useState } from "react";
import { t, tk } from "../../i18n";
import { REASON_LABEL, type Decision, type Reason, type ScreenRow } from "../../lib/screeningTypes";
import type { DocLinks } from "../../lib/apiOa";
import { OpenDocButton } from "../../components/OpenDocButton";

interface Props {
  row: ScreenRow;
  reason: Reason;
  links: DocLinks | undefined;
  onDecide: (decision: Decision | null, reason?: Reason, note?: string) => void;
  checked: boolean;
  onCheck: () => void;
}

const AI_LABEL = { include: tk("Masuk"), exclude: tk("Keluar"), unsure: tk("Ragu") } as const;

/** One document to screen: title, abstract and keywords, with Include and Exclude. */
export function ScreenCard({ row, reason, links, onDecide, checked, onCheck }: Props) {
  const [open, setOpen] = useState(false);
  const [note, setNote] = useState(row.note);
  const meta = [row.authors, row.year ?? t("t.t."), row.sourceName].filter(Boolean).join(" · ");
  const long = (row.abstractText?.length ?? 0) > 420;

  return (
    <li className="scr-card" data-decision={row.decision || "none"} data-checked={checked}>
      <div className="scr-head">
        <input type="checkbox" className="scr-check" checked={checked} onChange={onCheck} aria-label={t("Pilih {title}", { title: row.title })} />
        <strong className="scr-title">{row.title}</strong>
        {row.decision ? (
          <span className="scr-badge" data-decision={row.decision}>
            {row.decision === "include" ? t("Masuk") : t(REASON_LABEL[row.reason || "other"])}
          </span>
        ) : null}
      </div>
      <span className="muted scr-meta">{meta}</span>
      {row.abstractText ? (
        <p className="scr-abstract" data-open={open || !long}>{row.abstractText}</p>
      ) : (
        <p className="muted scr-abstract">{t("Tanpa abstrak. Putuskan berdasarkan judul atau buka dokumennya.")}</p>
      )}
      {long ? (
        <button type="button" className="opt-link scr-more" onClick={() => setOpen((v) => !v)}>
          {open ? t("Ringkas") : t("Selengkapnya")}
        </button>
      ) : null}
      {row.keywords ? <span className="muted scr-keys">{row.keywords}</span> : null}
      {row.ai ? (
        <div className="scr-ai" data-ai={row.ai}>
          <span className="scr-ai-pill">{t("Saran AI: {s}", { s: t(AI_LABEL[row.ai]) })}</span>
          <span className="muted">{row.aiReason}</span>
          {!row.decision && row.ai !== "unsure" ? (
            <button type="button" className="opt-link" onClick={() => (row.ai === "include" ? onDecide("include") : onDecide("exclude", "topic", row.aiReason))}>
              {t("Ikuti saran")}
            </button>
          ) : null}
        </div>
      ) : null}
      <div className="scr-actions">
        <button type="button" className="btn" aria-pressed={row.decision === "include"} onClick={() => onDecide("include")}>{t("Masuk")}</button>
        <button type="button" className="btn" aria-pressed={row.decision === "exclude"} onClick={() => onDecide("exclude", reason, note)}>
          {t("Keluar: {reason}", { reason: t(REASON_LABEL[reason]).toLowerCase() })}
        </button>
        {row.decision ? <button type="button" className="btn" onClick={() => onDecide(null)}>{t("Batalkan keputusan")}</button> : null}
        <OpenDocButton links={links} />
        {row.decision === "exclude" ? (
          <input className="input scr-note" maxLength={200} value={note} placeholder={t("Catatan alasan (opsional)")}
            aria-label={t("Catatan alasan")} onChange={(e) => setNote(e.target.value)}
            onBlur={() => note !== row.note && onDecide("exclude", (row.reason || reason) as Reason, note)} />
        ) : null}
      </div>
    </li>
  );
}
