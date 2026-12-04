import { isDesktop } from "../lib/api";
import { completeScopusReferences, scopusReferencesPending } from "../lib/apiCollection";
import { t } from "../i18n";
import { RefsFetch } from "./RefsFetch";

/**
 * Fetches reference lists from the Scopus Abstract Retrieval API for Scopus documents
 * that have none. Shown only while such documents exist.
 */
export function CompleteScopusRefs({ onDone }: { onDone: () => void }) {
  if (!isDesktop()) return null;
  return (
    <RefsFetch
      pending={scopusReferencesPending}
      complete={completeScopusReferences}
      onDone={onDone}
      hideWhenDone
      texts={{
        checking: t("Memeriksa dokumen Scopus tanpa rujukan..."),
        allDone: t("Semua dokumen Scopus sudah dicek ke Scopus."),
        waiting: (n) => t("{n} dokumen dari Scopus belum memiliki daftar rujukan. Daftar rujukan dapat diambil langsung dari Scopus.", { n }),
        button: t("Lengkapi rujukan dari Scopus"),
        note: t("Memerlukan kunci API Elsevier dan langganan Scopus institusi (jaringan kampus atau token institusi). Setiap dokumen dihitung dalam kuota mingguan kunci API."),
        duration: t("Sekitar 1 menit per 100 dokumen. Bisa dijalankan lagi untuk sisanya."),
      }}
    />
  );
}
