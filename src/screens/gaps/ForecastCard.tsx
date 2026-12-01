import type { KeywordForecast } from "../../lib/apiDeep";
import { formatDecimal, formatInt } from "../../lib/format";
import { t, tk } from "../../i18n";

const STATUS = { rising: tk("Diprediksi naik"), early: tk("Sinyal dini"), stable: tk("Stabil"), falling: tk("Diprediksi turun") } as const;
const pct = (v: number) => `${formatDecimal(v * 100, 1)}%`;

/** Share per year as bars, then the projected years as a range. */
function Spark({ item }: { item: KeywordForecast }) {
  const cap = Math.max(...item.shares, 0.0001) * 2;
  // The upper end is capped at twice the largest observed share, so a wide range does not flatten the bars.
  const all = [...item.shares, ...item.next.map((p) => Math.min(p.high, cap))];
  const max = Math.max(...all, 0.0001);
  const w = 22;
  const h = 48;
  const y = (v: number) => h - (v / max) * h;
  return (
    <svg className="fc-spark" viewBox={`0 0 ${(item.shares.length + item.next.length) * w} ${h + 14}`} role="img" aria-label={t(STATUS[item.status])}>
      {item.shares.map((s, i) => <rect key={i} x={i * w + 3} y={y(s)} width={w - 6} height={h - y(s)} className="fc-bar" />)}
      {item.next.map((p, i) => {
        const x = (item.shares.length + i) * w + w / 2;
        return (
          <g key={p.year}>
            <line x1={x} x2={x} y1={y(Math.min(p.high, cap))} y2={y(p.low)} className="fc-range" />
            <circle cx={x} cy={y(p.share)} r={3} className="fc-point" />
          </g>
        );
      })}
      {[...item.years, ...item.next.map((p) => p.year)].map((yr, i) => (
        <text key={yr} x={i * w + w / 2} y={h + 12} textAnchor="middle" className="fc-year">{String(yr).slice(2)}</text>
      ))}
    </svg>
  );
}

export function ForecastCard({ item: k }: { item: KeywordForecast }) {
  const next = k.next[0];
  return (
    <article className="sem-card fc-card" data-status={k.status}>
      <div className="sem-head">
        <strong>{k.label}</strong>
        <span className="fc-status">{t(STATUS[k.status])}</span>
        {!k.confident ? <span className="fc-weak" title={t("Jumlah paper per tahun terlalu sedikit sehingga kisaran perkiraannya sangat lebar")}>{t("Data terbatas")}</span> : null}
        <span className="muted num">{t("{n} dokumen", { n: formatInt(k.documents) })}</span>
      </div>
      <Spark item={k} />
      <p className="muted sem-recent">
        {t("Pada {year}, kata kunci ini muncul di {now} paper. Perkiraan untuk {ny} adalah {next} (kisaran {low} hingga {high}). Proporsinya berubah {g} per tahun, dan laju sitasi paper terbarunya {c} kali rata-rata koleksi.", {
          now: pct(k.shares[k.shares.length - 1] ?? 0), year: k.years[k.years.length - 1], next: pct(next.share), ny: next.year,
          low: pct(next.low), high: next.high >= 0.5 ? t("lebih dari 50%") : pct(next.high), g: `${k.growth >= 0 ? "+" : ""}${formatDecimal(k.growth * 100, 0)}%`, c: formatDecimal(k.citationRatio, 1),
        })}
      </p>
    </article>
  );
}
