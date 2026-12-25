import { useState } from "react";
import { t } from "../i18n";
import { isDesktop } from "../lib/api";
import { openRetractionNotice } from "../lib/apiRetractions";

/** Opens the retraction notice of a document in the default browser. */
export function NoticeButton({ id }: { id: number }) {
  const [error, setError] = useState<string | null>(null);
  const open = () => {
    if (!isDesktop()) return;
    setError(null);
    openRetractionNotice(id).catch((e: unknown) => setError(e instanceof Error ? e.message : String(e)));
  };
  return (
    <>
      <button type="button" className="link-btn" onClick={open}>{t("Buka pemberitahuan")}</button>
      {error ? <span className="refs-error" role="alert">{error}</span> : null}
    </>
  );
}
