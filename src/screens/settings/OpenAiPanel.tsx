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
      intro={fill(t("Dipakai untuk saran skrining AI dan topik semantik. Buat kunci di {link}; pemakaian ditagih OpenAI per permintaan, terpisah dari langganan ChatGPT. Judul dan abstrak dokumen dikirim ke OpenAI hanya saat Anda menekan tombol fitur AI."),
        { link: link("platform.openai.com/api-keys") })}
    />
  );
}
