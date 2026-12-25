import { useEffect, useState } from "react";
import { t } from "../../i18n";
import { isDesktop } from "../../lib/api";
import { aiProvider, setAiProvider, type AiProvider } from "../../lib/apiAi";
import { DeepSeekPanel } from "./DeepSeekPanel";
import { GeminiPanel } from "./GeminiPanel";
import { OpenAiPanel } from "./OpenAiPanel";

const OPTIONS: [AiProvider, string][] = [["openai", "OpenAI"], ["gemini", "Google Gemini"], ["deepseek", "DeepSeek"]];

/** Which AI provider the AI features use, followed by the key of that provider. */
export function AiPanel() {
  const [provider, setProvider] = useState<AiProvider>("openai");
  const [error, setError] = useState<string | null>(null);
  useEffect(() => {
    if (isDesktop()) void aiProvider().then(setProvider).catch(() => undefined);
  }, []);
  const pick = async (p: AiProvider) => {
    if (p === provider) return;
    try {
      setProvider(await setAiProvider(p));
      setError(null);
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    }
  };
  return (
    <>
      <section className="settings-card" aria-labelledby="ai-provider-title">
        <div className="ph" id="ai-provider-title">{t("Penyedia AI")}</div>
        <div className="settings-body">
          <p className="muted">{t("Pilih layanan yang digunakan untuk saran skrining, topik semantik, pemeriksaan mendalam, draf tinjauan, dan asisten riset. Judul dan abstrak hanya dikirim ke penyedia yang dipilih saat Anda menjalankan fitur AI, dan teks PDF hanya setelah Anda menyetujuinya. Vektor makna disimpan per model, sehingga perlu dibuat ulang setelah penyedia diganti.")}</p>
          <div className="opt-seg" role="group" aria-label={t("Penyedia AI")}>
            {OPTIONS.map(([v, label]) => (
              <button key={v} type="button" aria-pressed={provider === v} disabled={!isDesktop()} onClick={() => void pick(v)}>{label}</button>
            ))}
          </div>
          {error ? <p className="message" data-kind="error" role="alert">{error}</p> : null}
        </div>
      </section>
      {provider === "gemini" ? <GeminiPanel /> : provider === "deepseek" ? <DeepSeekPanel /> : <OpenAiPanel />}
    </>
  );
}
