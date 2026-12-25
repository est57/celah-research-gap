import { useState } from "react";
import { t } from "../../i18n";
import { SHARES, type DualState } from "../../lib/apiDual";

interface Props {
  state: DualState;
  disabled: boolean;
  /** A share draws a new set; null saves the current one again. */
  onSend: (share: number | null) => void;
}

/** Choosing how much of the collection the second researcher screens, and saving the file. */
export function DualSend({ state, disabled, onSend }: Props) {
  const [share, setShare] = useState(100);
  const [asking, setAsking] = useState(false);
  const started = state.role === "first";
  if (started && !asking) {
    return (
      <>
        <button type="button" className="btn" disabled={disabled} onClick={() => onSend(null)}>{t("Simpan berkas lagi")}</button>
        <button type="button" className="btn" disabled={disabled} onClick={() => setAsking(true)}>{t("Mulai dari awal")}</button>
      </>
    );
  }
  return (
    <>
      {started ? <span>{t("Berkas lama tidak berlaku lagi, dan hasil dari rekan beserta kappa dihapus. Keputusan skrining Anda tetap.")}</span> : null}
      <label className="muted">{t("Dokumen yang dikirim")}{" "}
        <select className="input" value={share} onChange={(e) => setShare(Number(e.target.value))}>
          {SHARES.map((n) => <option key={n} value={n}>{n === 100 ? t("Semua dokumen") : t("{n}% dipilih acak", { n })}</option>)}
        </select>
      </label>
      <button type="button" className="btn btn-primary" disabled={disabled} onClick={() => { setAsking(false); onSend(share); }}>{t("Simpan berkas untuk rekan")}</button>
      {started ? <button type="button" className="btn" onClick={() => setAsking(false)}>{t("Batal")}</button> : null}
    </>
  );
}
