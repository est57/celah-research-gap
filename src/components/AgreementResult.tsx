import { t, tk } from "../i18n";
import type { Agreement } from "../lib/apiAudit";
import { formatDecimal, formatInt } from "../lib/format";

const STRENGTH = { poor: tk("buruk"), slight: tk("sangat lemah"), fair: tk("cukup"), moderate: tk("sedang"), substantial: tk("kuat"), "almost perfect": tk("hampir sempurna") } as const;

interface Props {
  a: Agreement;
  /** Row headings: the first rater includes, excludes. */
  rows: [string, string];
  /** Column headings: the second rater includes, excludes. */
  cols: [string, string];
}

/** Cohen's kappa of two raters with the table it comes from. */
export function AgreementResult({ a, rows, cols }: Props) {
  return (
    <div className="agree-result">
      <p><strong>{t("Cohen's kappa {k}", { k: formatDecimal(a.kappa, 2) })}</strong> · {t("kategori {s}", { s: t(STRENGTH[a.strength]) })} · {t("kesepakatan {p}% dari {n} dokumen", { p: formatDecimal(a.observed * 100, 0), n: formatInt(a.n) })}</p>
      <table className="agree-table">
        <thead><tr><th /><th>{cols[0]}</th><th>{cols[1]}</th></tr></thead>
        <tbody>
          {rows.map((label, i) => <tr key={label}><th>{label}</th><td>{a.table[i][0]}</td><td>{a.table[i][1]}</td></tr>)}
        </tbody>
      </table>
    </div>
  );
}
