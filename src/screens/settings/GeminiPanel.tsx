import { fill } from "../../components/fill";
import { useApiKey } from "../../hooks/useApiKey";
import { t } from "../../i18n";
import { ApiKeyPanel } from "./ApiKeyPanel";

const link = (url: string) => <span className="num select">{url}</span>;

/** Google Gemini API key, used when Gemini is the chosen AI provider. */
export function GeminiPanel() {
  const key = useApiKey("gemini");
  return (
    <ApiKeyPanel
      api={key}
      id="gemini"
      title={t("Kunci API Google Gemini (fitur AI)")}
      host="generativelanguage.googleapis.com"
      intro={fill(t("Buat kunci di {link}. Biaya pemakaian ditagih oleh Google sesuai paket Gemini API Anda. Pada paket gratis, Google dapat memakai data yang dikirim untuk meningkatkan layanannya, sehingga untuk data yang bersifat rahasia sebaiknya gunakan paket berbayar."),
        { link: link("aistudio.google.com/apikey") })}
    />
  );
}
