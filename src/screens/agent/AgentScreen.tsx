import { useState, type FormEvent } from "react";
import { Tabs } from "../../components/shell/Tabs";
import { useAgent } from "../../hooks/useAgent";
import { t, tk } from "../../i18n";
import { AgentAnswer } from "./AgentAnswer";
import { AgentSteps } from "./AgentSteps";

const EXAMPLES = [
  tk("Celah riset mana di koleksi saya yang paling layak untuk skripsi? Periksa dua kandidat teratas secara mendalam."),
  tk("Topik apa yang diprediksi naik dua tahun ke depan, dan adakah temuan yang saling bertentangan di dalamnya?"),
  tk("Susun draf tinjauan pustaka untuk topik terbesar di koleksi saya."),
];

/** Research assistant: a request in plain words, carried out with Celah's own analyses. */
export function AgentScreen({ onDataChanged }: { onDataChanged: () => void }) {
  const { run, busy, error, desktop, ask, decide, reset } = useAgent();
  const [prompt, setPrompt] = useState("");
  const submit = (e: FormEvent) => {
    e.preventDefault();
    if (prompt.trim().length < 3) return;
    void ask(prompt, Boolean(run?.answer)).then(() => setPrompt(""));
  };
  const onDecide = (approve: boolean) => void decide(approve).then(() => approve && onDataChanged());

  return (
    <>
      <Tabs label={t("Asisten riset")} tabs={[{ id: "agent", label: t("Asisten riset") }]} active="agent" onChange={() => undefined} />
      <div className="agent-screen">
        <p className="muted matrix-intro">
          {t("Tuliskan pertanyaan atau tugas riset. Asisten menjalankan analisis Celah pada koleksi Anda, seperti Gap Explorer, uji mendalam, prediksi tren, dan topik semantik, lalu merangkum hasilnya beserta buktinya. Langkah yang menambah atau mengubah data selalu menunggu persetujuan Anda, dan setiap langkah dicatat.")}
        </p>
        {!desktop ? <div className="notice">{t("Pratinjau browser: percakapan di halaman ini adalah data contoh.")}</div> : null}
        <form className="agent-form" onSubmit={submit}>
          <label htmlFor="agent-q" className="sr-only">{t("Permintaan untuk asisten")}</label>
          <textarea id="agent-q" className="input" rows={3} maxLength={2000} value={prompt} placeholder={t("mis. Celah mana yang masih terbuka dan datasetnya tersedia?")}
            onChange={(e) => setPrompt(e.target.value)} />
          <div className="topic-draft-bar">
            <button type="submit" className="btn btn-primary" disabled={!desktop || busy || prompt.trim().length < 3}>
              {busy ? t("Asisten sedang bekerja...") : run?.answer ? t("Kirim pertanyaan lanjutan") : t("Kirim")}
            </button>
            {run ? <button type="button" className="btn" disabled={busy} onClick={() => void reset()}>{t("Percakapan baru")}</button> : null}
          </div>
        </form>
        {!run ? (
          <div className="agent-examples">
            <span className="muted">{t("Contoh permintaan")}</span>
            {EXAMPLES.map((x) => <button key={x} type="button" className="btn agent-example" onClick={() => setPrompt(t(x))}>{t(x)}</button>)}
          </div>
        ) : (
          <section className="pnl agent-run">
            <div className="ph">{run.prompt}</div>
            <div className="agent-body">
              <AgentSteps steps={run.steps} pending={run.pending} busy={busy} onDecide={onDecide} />
              {busy && !run.pending ? <p className="muted">{t("Asisten sedang merencanakan langkah berikutnya...")}</p> : null}
              {run.answer ? <AgentAnswer text={run.answer} /> : null}
              {run.error || error ? <p className="refs-error" role="alert">{run.error ?? error}</p> : null}
              {run.answer ? <p className="muted deep-note">{t("Jawaban disusun AI dari hasil analisis koleksi Anda. Periksa kembali angka dan kutipan di layar terkait sebelum digunakan.")}</p> : null}
            </div>
          </section>
        )}
      </div>
    </>
  );
}
