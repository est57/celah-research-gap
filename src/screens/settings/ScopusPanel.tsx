import { fill } from "../../components/fill";
import { useApiKey } from "../../hooks/useApiKey";
import { t } from "../../i18n";
import { ApiKeyPanel } from "./ApiKeyPanel";

const link = (url: string) => <span className="num select">{url}</span>;

/** Elsevier API key for Scopus search, and the optional institutional token for use off campus. */
export function ScopusPanel() {
  const key = useApiKey("scopus");
  const token = useApiKey("scopus_token");
  return (
    <>
      <ApiKeyPanel
        api={key}
        id="scopus"
        title={t("Kunci API Scopus (Elsevier)")}
        host="api.elsevier.com"
        intro={fill(t("Dengan kunci ini Scopus muncul sebagai sumber di form pencarian. Buat kunci gratis di {link} memakai akun Elsevier institusi Anda. Hasil lengkap hanya tersedia bila institusi Anda berlangganan Scopus dan Anda memakai jaringan kampus atau token institusi."),
          { link: link("dev.elsevier.com/apikey/manage") })}
      />
      {key.status.configured ? (
        <ApiKeyPanel
          api={token}
          id="scopus-token"
          title={t("Token institusi Scopus (opsional)")}
          host="api.elsevier.com"
          intro={t("Diperlukan hanya untuk mencari Scopus dari luar jaringan kampus. Token diminta ke perpustakaan atau admin Scopus institusi Anda, dan terikat pada kunci API di atas.")}
        />
      ) : null}
    </>
  );
}
