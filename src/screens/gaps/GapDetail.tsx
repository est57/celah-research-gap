import { formatInt } from "../../lib/format";
import { t } from "../../i18n";
import { KIND_INFO, type Gap } from "../../lib/gapTypes";
import type { ScreenId } from "../../nav";
import { CheckResult } from "./CheckResult";
import { Collaborators } from "./Collaborators";
import { FramingSection } from "./FramingSection";
import { kindLabel } from "./labels";
import { OpenDocButton } from "../../components/OpenDocButton";
import { RetractionBadge } from "../../components/RetractionBadge";
import { useDocLinks } from "../../hooks/useDocLinks";
import { EvidenceExport } from "./EvidenceExport";
import { DeepCheckPanel } from "./DeepCheckPanel";

interface Props {
  gap: Gap;
  onNavigate: (screen: ScreenId, tab?: string) => void;
}

export function GapDetail({ gap, onNavigate }: Props) {
  const links = useDocLinks(gap.evidence.map((e) => e.paperId));
  return (
    <article className="gap-detail">
      <header className="gap-head">
        <div className="gap-tags">
          <span className="kind-tag" style={{ background: KIND_INFO[gap.kind].color }}>{kindLabel(gap.kind)}</span>
          <span className="muted">{t("Kepercayaan")} <b className="ink">{t(gap.confidence)}</b></span>
        </div>
        <h1>{gap.title}</h1>
      </header>
      <p className="gap-statement">{gap.statement}</p>

      <section className="gap-section">
        <h2>{t("Dibangun dari sinyal analisis")}</h2>
        <div className="signal-table">
          {gap.signals.map((s, i) => (
            <div key={i} className="signal-row">
              <span className="signal-name">{s.analysis}</span>
              <span>{s.finding}</span>
              <button type="button" className="link-btn" onClick={() => onNavigate(s.screen, s.tab)}>{t("Buka")}</button>
            </div>
          ))}
        </div>
      </section>

      <section className="gap-section">
        <h2>{t("Bukti dari dokumen")}</h2>
        <EvidenceExport paperIds={gap.evidence.map((e) => e.paperId)} />
        {gap.evidence.map((e, i) => (
          <div key={e.paperId} className="evidence">
            <span className="num muted">[{i + 1}]</span>
            <div className="evidence-body">
              {e.quote ? <q className="evidence-quote">{e.quote}</q> : <span className="evidence-title">{e.title}</span>}
              <span className="muted evidence-src">
                {e.page ? `${t("hlm. PDF {n}", { n: e.page })} · ` : ""}
                {e.quote ? `${e.title} · ` : ""}
                {e.authors || "-"} · {e.year ?? "-"}
                {e.source ? ` · ${e.source}` : ""} · {t("{n} sitasi", { n: formatInt(e.citedBy) })}
              </span>
              {e.authorNote ? (
                <span className="muted evidence-note">{t("Saran penulis (hlm. PDF {n}):", { n: e.authorNote.page ?? "-" })} <q>{e.authorNote.text}</q></span>
              ) : null}
            </div>
            <span className="evidence-side">
              <span className="role-pill" data-role={e.role}>{t(e.role)}</span>
              <RetractionBadge status={links.get(e.paperId)?.retraction} />
              <OpenDocButton links={links.get(e.paperId)} />
            </span>
          </div>
        ))}
      </section>

      <DeepCheckPanel gapKey={gap.key} />

      {gap.check ? (
        <section className="gap-section">
          <h2>{t("Verifikasi terhadap literatur terbaru")}</h2>
          <CheckResult check={gap.check} limit={3} />
        </section>
      ) : null}

      <FramingSection framing={gap.framing} />
      <Collaborators gapKey={gap.key} />
    </article>
  );
}
