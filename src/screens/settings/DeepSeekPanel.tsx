import { fill } from "../../components/fill";
import { useApiKey } from "../../hooks/useApiKey";
import { t } from "../../i18n";
import { ApiKeyPanel } from "./ApiKeyPanel";

const link = (url: string) => <span className="num select">{url}</span>;

/** DeepSeek API key, used when DeepSeek is the chosen AI provider. */
export function DeepSeekPanel() {
  const key = useApiKey("deepseek");
  return (
    <ApiKeyPanel
      api={key}
      id="deepseek"
      title={t("Kunci API DeepSeek (fitur AI)")}
      host="api.deepseek.com"
      intro={fill(t("Buat kunci di {link}. Biaya pemakaian ditagih oleh DeepSeek per permintaan. Data diproses di server DeepSeek di Tiongkok, sehingga periksa kebijakan institusi Anda sebelum mengirim data yang bersifat rahasia. DeepSeek tidak menyediakan vektor makna, sehingga topik semantik dan fitur turunannya tidak tersedia."),
        { link: link("platform.deepseek.com/api_keys") })}
    />
  );
}
