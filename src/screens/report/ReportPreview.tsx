import { t, tk } from "../../i18n";
import type { Report } from "../../lib/reportTypes";

export type PreviewView = "draft" | "bibtex" | "ris";

const VIEWS: [PreviewView, string][] = [["draft", tk("Draf")], ["bibtex", "BibTeX"], ["ris", "RIS"]];

interface Props {
  report: Report;
  view: PreviewView;
  copyStatus: string | null;
  onView: (v: PreviewView) => void;
  onCopy: () => void;
}

export function ReportPreview({ report, view, copyStatus, onView, onCopy }: Props) {
  return (
    <section className="report-preview" aria-label={t("Pratinjau laporan")}>
      <div className="report-bar">
        <div className="opt-seg report-views" role="group" aria-label={t("Tampilan pratinjau")}>
          {VIEWS.map(([v, label]) => (
            <button key={v} type="button" aria-pressed={view === v} onClick={() => onView(v)}>{t(label)}</button>
          ))}
        </div>
        {copyStatus ? <span className="muted report-copied" role="status">{copyStatus}</span> : null}
        <button type="button" className="btn" onClick={onCopy}>{view === "draft" ? t("Salin teks") : t("Salin")}</button>
      </div>
      {report.retracted.length ? (
        <div className="notice report-retracted" role="alert">
          {t("Draf ini mengutip dokumen yang sudah ditarik: {titles}. Tinjau kembali sebelum digunakan.", { titles: report.retracted.join("; ") })}
        </div>
      ) : null}
      <div className="report-scroll">
        {view === "draft" ? (
          <article className="paper">
            <h1>{report.title}</h1>
            <p>{report.intro}</p>
            {report.paragraphs.map((p, i) => (
              <section key={p.key}>
                <h2>{`${i + 1}. ${p.heading}`}</h2>
                <p>{p.text}</p>
                {p.framing ? (
                  <div className="paper-framing">
                    <p><strong>{t("Masalah penelitian")}.</strong> {p.framing.problem}</p>
                    <p><strong>{t("Pertanyaan penelitian")}</strong></p>
                    <ol className="paper-list">{p.framing.questions.map((q, k) => <li key={q}>{`RQ${k + 1}. ${q}`}</li>)}</ol>
                    <p><strong>{t("Tujuan penelitian")}</strong></p>
                    <ol className="paper-list">{p.framing.objectives.map((o, k) => <li key={o}>{`RO${k + 1}. ${o}`}</li>)}</ol>
                  </div>
                ) : null}
              </section>
            ))}
            <h2>{report.referencesTitle}</h2>
            <ul className="paper-refs">
              {report.references.map((r) => <li key={r}>{r}</li>)}
            </ul>
          </article>
        ) : (
          <pre className="paper-code">{view === "bibtex" ? report.bibtex : report.ris}</pre>
        )}
      </div>
    </section>
  );
}

/** Plain text of the draft for pasting into a word processor. */
export function plainText(r: Report): string {
  const body = r.paragraphs.map((p, i) => {
    const f = p.framing;
    const block = f ? [
      `${t("Masalah penelitian")}. ${f.problem}`,
      [t("Pertanyaan penelitian"), ...f.questions.map((q, k) => `RQ${k + 1}. ${q}`)].join("\n"),
      [t("Tujuan penelitian"), ...f.objectives.map((o, k) => `RO${k + 1}. ${o}`)].join("\n"),
    ] : [];
    return [`${i + 1}. ${p.heading}`, p.text, ...block].join("\n\n");
  });
  return [r.title, r.intro, ...body, r.referencesTitle, r.references.join("\n")].join("\n\n");
}
