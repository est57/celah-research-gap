import { useState } from "react";
import { t } from "../../i18n";
import type { Framing } from "../../lib/gapTypes";

/** Research problem, questions (RQ1-RQ5) and objectives (RO1-RO5) of a gap, ready to copy. */
export function FramingSection({ framing }: { framing: Framing }) {
  const [copied, setCopied] = useState<string | null>(null);
  const text = [
    t("Masalah penelitian"), framing.problem, "",
    t("Pertanyaan penelitian"), ...framing.questions.map((q, i) => `RQ${i + 1}. ${q}`), "",
    t("Tujuan penelitian"), ...framing.objectives.map((o, i) => `RO${i + 1}. ${o}`),
  ].join("\n");
  const copy = async () => {
    try {
      await navigator.clipboard.writeText(text);
      setCopied(t("Tersalin"));
    } catch {
      setCopied(t("Gagal menyalin; pilih teks lalu salin manual."));
    }
  };

  return (
    <>
      <section className="gap-section">
        <h2>{t("Masalah penelitian")}</h2>
        <p className="framing-problem">{framing.problem}</p>
      </section>
      <section className="gap-section">
        <h2>{t("Pertanyaan penelitian")}</h2>
        {framing.questions.map((q, i) => (
          <div key={q} className="rq"><span className="num muted">{`RQ${i + 1}`}</span><span>{q}</span></div>
        ))}
      </section>
      <section className="gap-section">
        <h2>{t("Tujuan penelitian")}</h2>
        {framing.objectives.map((o, i) => (
          <div key={o} className="rq"><span className="num muted">{`RO${i + 1}`}</span><span>{o}</span></div>
        ))}
        <p className="muted gap-caveat">
          {t("Masalah, tujuan, dan pertanyaan ini dibuat dari pola data sebagai titik awal. Periksa dan rumuskan ulang sesuai konteks riset Anda.")}
        </p>
        <div className="about-actions">
          <button type="button" className="btn" onClick={() => void copy()}>{t("Salin masalah, tujuan, dan pertanyaan")}</button>
          {copied ? <span className="muted" role="status">{copied}</span> : null}
        </div>
      </section>
    </>
  );
}
