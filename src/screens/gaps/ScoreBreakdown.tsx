import { formatDecimal } from "../../lib/format";
import { t } from "../../i18n";
import type { Gap } from "../../lib/gapTypes";

/**
 * Why a gap scored what it did: each part with its weight, its contribution to the
 * score and the numbers behind it, so the score can be defended to a supervisor.
 */
export function ScoreBreakdown({ gap }: { gap: Gap }) {
  const weighted = gap.parts.filter((p) => p.weight > 0);
  const top = weighted.reduce<Gap["parts"][number] | null>((a, p) => (!a || p.value * p.weight > a.value * a.weight ? p : a), null);
  return (
    <div className="score-parts">
      {gap.parts.map((p) => (
        <div key={p.label} className="score-part">
          <div className="score-row">
            <span>{p.label}</span>
            <span className="score-track"><span style={{ width: `${p.value * 100}%` }} /></span>
            <span className="num">{formatDecimal(p.value, 2)}</span>
          </div>
          <span className="muted score-why">
            {p.weight > 0
              ? t("bobot {w}%, kontribusi {c}", { w: Math.round(p.weight * 100), c: formatDecimal(p.value * p.weight, 2) })
              : t("faktor pengali skor")}
            {p.why ? ` · ${p.why}` : ""}
          </span>
        </div>
      ))}
      {top ? <p className="score-note">{t("Kontribusi terbesar skor berasal dari {part}.", { part: top.label.toLowerCase() })}</p> : null}
      <p className="muted score-note">{gap.kind === "evidence"
        ? t("Kebaruan menunjukkan seberapa jarang gabungan ini dibahas, Bukti menunjukkan banyaknya data pendukung, dan Cakupan menunjukkan berapa banyak dokumen yang terbaca pada kedua aspek.")
        : t("Kebaruan menunjukkan seberapa jarang topik dibahas, Bukti menunjukkan banyaknya data pendukung, dan Momentum menunjukkan seberapa baru dokumennya dibandingkan koleksi.")}</p>
    </div>
  );
}
