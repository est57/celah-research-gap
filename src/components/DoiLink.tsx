import { useState } from "react";
import { isDesktop } from "../lib/api";
import { openDocument } from "../lib/apiOa";
import { t } from "../i18n";

/** The DOI as a link: opens the open-access copy when Celah knows one, else the publisher page. */
export function DoiLink({ id, doi }: { id: number; doi: string | null }) {
  const [error, setError] = useState<string | null>(null);
  if (!doi) return null;
  const open = () => {
    if (!isDesktop()) return;
    setError(null);
    openDocument(id).catch((e: unknown) => setError(e instanceof Error ? e.message : String(e)));
  };
  return (
    <span className="doi-link">
      <button type="button" className="link-btn num" onClick={open} title={t("Buka dokumen di browser")}>{`doi.org/${doi}`}</button>
      {error ? <span className="refs-error" role="alert">{error}</span> : null}
    </span>
  );
}
