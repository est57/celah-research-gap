import { t } from "../i18n";
import type { Retraction } from "../lib/apiRetractions";

/** "Ditarik" or "Dipertanyakan" beside a document; nothing when there is no notice. */
export function RetractionBadge({ status }: { status: Retraction | null | undefined }) {
  if (!status) return null;
  const retracted = status === "retracted";
  return (
    <span className="retract-badge" data-status={status}
      title={retracted ? t("Artikel ini sudah ditarik oleh penerbit atau penulisnya.") : t("Penerbit menyatakan keraguan atas artikel ini.")}>
      {retracted ? t("Ditarik") : t("Dipertanyakan")}
    </span>
  );
}
