import { fill } from "../../components/fill";
import { useApiKey } from "../../hooks/useApiKey";
import { t } from "../../i18n";
import { ApiKeyPanel } from "./ApiKeyPanel";

const link = (url: string) => <span className="num select">{url}</span>;

/** OpenAI API key for AI screening suggestions and semantic topics. */
export function OpenAiPanel() {
  const key = useApiKey("openai");
  return (
    <ApiKeyPanel
      api={key}
      id="openai"
      title={t("Kunci API OpenAI (fitur AI)")}
      host="api.openai.com"
      intro={fill(t("Digunakan untuk saran skrining, topik semantik, dan fitur AI lainnya. Buat kunci di {link}. Biaya pemakaian ditagih oleh OpenAI per permintaan dan terpisah dari langganan ChatGPT. Judul dan abstrak hanya dikirim ke OpenAI saat Anda menjalankan fitur AI, dan teks PDF hanya setelah Anda menyetujuinya."),
        { link: link("platform.openai.com/api-keys") })}
    />
  );
}
