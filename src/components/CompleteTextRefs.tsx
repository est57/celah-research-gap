import { isDesktop } from "../lib/api";
import { completeTextReferences, textReferencesPending } from "../lib/apiCollection";
import { t } from "../i18n";
import { RefsFetch } from "./RefsFetch";

/** Fetches reference lists from Crossref by DOI for documents that have none, then reloads the analyses. */
export function CompleteTextRefs({ onDone }: { onDone: () => void }) {
  if (!isDesktop()) return <p className="muted refs-help">{t("Melengkapi rujukan dari Crossref hanya berjalan di aplikasi desktop.")}</p>;
  return (
    <RefsFetch
      pending={textReferencesPending}
      complete={completeTextReferences}
      onDone={onDone}
      texts={{
        checking: t("Memeriksa dokumen ber-DOI tanpa rujukan..."),
        allDone: t("Semua dokumen ber-DOI sudah dicek ke Crossref."),
        waiting: (n) => t("{n} dokumen memiliki DOI tetapi belum memiliki daftar rujukan. Daftar rujukan dapat diambil dari Crossref.", { n }),
        button: t("Lengkapi rujukan dari Crossref"),
        duration: t("Sekitar 15 detik per 600 dokumen. Bisa dijalankan lagi untuk sisanya."),
      }}
    />
  );
}
