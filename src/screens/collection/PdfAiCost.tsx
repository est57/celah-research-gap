import { t } from "../../i18n";
import { formatDecimal } from "../../lib/format";

/** A rough cost. The month is when the prices in ai_cost.rs were checked. */
export function PdfAiCost({ label, usd }: { label: string; usd: number }) {
  const cost = formatDecimal(Math.max(0.01, Math.ceil(usd * 100) / 100), 2);
  return <span>{t("Perkiraan biaya: sekitar US${cost}, menurut tarif {ai} per Desember 2026. Tagihan sebenarnya dapat berbeda.", { cost, ai: label })}</span>;
}
