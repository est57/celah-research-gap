import { useEffect, useRef, useState } from "react";
import { isDesktop } from "../../lib/api";
import { checkUpdate, installUpdate, type UpdateInfo } from "../../lib/apiApp";
import { t } from "../../i18n";

const SKIP_KEY = "celah.update.skip";
/** Waits a little after start so the check does not compete with loading the collection. */
const DELAY_MS = 4000;
const DEMO: UpdateInfo = { version: "0.1.12", current: "0.1.11", notes: "Contoh catatan rilis untuk pratinjau browser." };

/** Shows a dialog once per start when a newer signed release exists, unless the user skipped that version. */
export function UpdatePrompt() {
  const [info, setInfo] = useState<UpdateInfo | null>(null);
  const [installing, setInstalling] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const ref = useRef<HTMLDialogElement>(null);

  useEffect(() => {
    // The browser preview shows a sample dialog only when asked for with #update-demo.
    if (!isDesktop()) {
      if (import.meta.env.DEV && location.hash === "#update-demo") setInfo(DEMO);
      return;
    }
    const timer = window.setTimeout(() => {
      // No network or no feed is not worth a message at start; Settings shows such errors.
      checkUpdate().then((u) => { if (u && localStorage.getItem(SKIP_KEY) !== u.version) setInfo(u); }).catch(() => undefined);
    }, DELAY_MS);
    return () => window.clearTimeout(timer);
  }, []);

  useEffect(() => {
    if (info && ref.current && !ref.current.open) ref.current.showModal();
  }, [info]);

  if (!info) return null;
  const close = () => {
    ref.current?.close();
    setInfo(null);
  };
  const skip = () => {
    localStorage.setItem(SKIP_KEY, info.version);
    close();
  };
  const install = async () => {
    setInstalling(true);
    setError(null);
    try {
      await installUpdate();
    } catch (e) {
      setError(e instanceof Error ? e.message : String(e));
      setInstalling(false);
    }
  };

  return (
    <dialog ref={ref} className="update-dialog" aria-labelledby="update-title" onCancel={(e) => { if (installing) e.preventDefault(); else setInfo(null); }}>
      <h2 id="update-title">{t("Versi baru Celah tersedia")}</h2>
      <p>{t("Celah {version} sudah dapat dipasang. Versi yang Anda gunakan saat ini adalah {current}.", { version: info.version, current: info.current })}</p>
      {info.notes ? <div className="update-dialog-notes">{info.notes}</div> : null}
      <p className="muted">{t("Berkas pembaruan diperiksa tanda tangannya sebelum dipasang, dan koleksi Anda tidak ikut berubah. Aplikasi akan dimulai ulang setelah pemasangan selesai.")}</p>
      {error ? <p className="refs-error" role="alert">{error}</p> : null}
      <div className="update-dialog-actions">
        <button type="button" className="btn" disabled={installing} onClick={skip}>{t("Lewati versi ini")}</button>
        <button type="button" className="btn" disabled={installing} onClick={close}>{t("Nanti saja")}</button>
        <button type="button" className="btn btn-primary" disabled={installing} onClick={() => void install()}>
          {installing ? t("Mengunduh dan memasang...") : t("Perbarui sekarang")}
        </button>
      </div>
    </dialog>
  );
}
