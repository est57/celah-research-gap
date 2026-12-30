import { useState } from "react";
import { t } from "../../../i18n";
import { isDesktop } from "../../../lib/api";
import { applyEvidenceTemplate, type EvidenceAxis, type EvidenceTemplate } from "../../../lib/apiEvidence";

interface Props {
  templates: EvidenceTemplate[];
  axes: EvidenceAxis[];
  onDone: () => void;
  /** Opens an empty axis form. */
  onOwn: () => void;
  onClose?: () => void;
}

/** Ready-made aspects for a field, or one of the researcher's own. */
export function EvidenceTemplates({ templates, axes, onDone, onOwn, onClose }: Props) {
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const have = new Set(axes.map((a) => a.name.toLowerCase()));
  const apply = async (id: string) => {
    setBusy(true);
    setError(null);
    try {
      if (isDesktop()) await applyEvidenceTemplate(id);
      onDone();
    } catch (e) {
      setError(e instanceof Error ? e.message : String(e));
    } finally {
      setBusy(false);
    }
  };
  return (
    <section className="pnl">
      <div className="ph">
        {t("Pilih templat aspek")}
        {onClose ? <button type="button" className="btn ev-close" onClick={onClose}>{t("Tutup")}</button> : null}
      </div>
      <div className="ev-body">
        <div className="ev-cards">
          {templates.map((x, i) => {
            const left = x.axes.filter((a) => !have.has(a.toLowerCase()));
            return (
              <article key={x.id} className="ev-card">
                <strong>{x.name}</strong>
                <span className="muted">{x.note}</span>
                <span>{x.axes.join(", ")}</span>
                <button type="button" className={i === 0 && axes.length === 0 ? "btn btn-primary" : "btn"} disabled={busy || left.length === 0} onClick={() => void apply(x.id)}>
                  {left.length === 0 ? t("Sudah dipakai") : t("Pakai templat")}
                </button>
              </article>
            );
          })}
          <article className="ev-card">
            <strong>{t("Aspek sendiri")}</strong>
            <span className="muted">{t("Untuk bidang yang memerlukan kategori khusus")}</span>
            <span>{t("Tentukan nama, kategori, dan istilahnya")}</span>
            <button type="button" className="btn" onClick={onOwn}>{t("Buat aspek")}</button>
          </article>
        </div>
        {error ? <p className="delete-error" role="alert">{error}</p> : null}
      </div>
    </section>
  );
}
