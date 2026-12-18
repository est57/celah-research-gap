import { useEffect, useState, type ReactNode } from "react";
import { ScreenMessage } from "../../components/ScreenMessage";
import { isDesktop } from "../../lib/api";
import { aiProvider, embedDocuments, embeddingsPending, nameSemanticTopics, semanticTopics, type SemanticTopics, type TopicName } from "../../lib/apiAi";
import { formatInt } from "../../lib/format";
import { t } from "../../i18n";
import { SemanticCard } from "./SemanticCard";

const sample = import.meta.env.DEV ? () => import("../../dev/sampleSemantic").then((m) => m.SAMPLE_SEMANTIC) : null;
const KS = [0, 4, 6, 8, 10, 12];

/** Topics grouped by the meaning of titles and abstracts (provider embeddings), not by shared keywords. */
export function SemanticView({ version }: { version: number }) {
  const [k, setK] = useState(0);
  const [data, setData] = useState<SemanticTopics | null>(null);
  const [names, setNames] = useState<TopicName[]>([]);
  const [pending, setPending] = useState<number | null>(null);
  const [busy, setBusy] = useState<"embed" | "name" | null>(null);
  const [note, setNote] = useState<{ text: string; error: boolean } | null>(null);
  const desktop = isDesktop();
  // DeepSeek has no embedding API, so no vectors can be built while it is the provider.
  const [noVectors, setNoVectors] = useState(false);
  useEffect(() => {
    if (desktop) aiProvider().then((p) => setNoVectors(p === "deepseek")).catch(() => undefined);
  }, [desktop]);

  const load = () => {
    setNames([]);
    (desktop ? semanticTopics(k) : (sample?.() ?? Promise.resolve(null))).then(setData).catch((e: unknown) => setNote({ text: e instanceof Error ? e.message : String(e), error: true }));
    if (desktop) embeddingsPending().then(setPending).catch(() => undefined);
  };
  useEffect(load, [desktop, k, version]);

  const act = async (kind: "embed" | "name") => {
    setBusy(kind);
    setNote(null);
    try {
      if (kind === "embed") {
        const r = await embedDocuments();
        setNote(r.error ? { text: r.error, error: true } : { text: t("Vektor makna dibuat untuk {n} dokumen.", { n: formatInt(r.embedded) }), error: false });
        load();
      } else {
        setNames(await nameSemanticTopics(k));
      }
    } catch (e) {
      setNote({ text: e instanceof Error ? e.message : String(e), error: true });
    } finally {
      setBusy(null);
    }
  };

  let main: ReactNode;
  if (!data) main = <ScreenMessage>{note?.error ? <span role="alert">{note.text}</span> : t("Mengelompokkan dokumen...")}</ScreenMessage>;
  else if (data.topics.length === 0 && noVectors) main = <ScreenMessage>{t("Topik semantik memerlukan vektor makna, sedangkan DeepSeek tidak menyediakannya. Pilih OpenAI atau Google Gemini di Pengaturan untuk memakai fitur ini.")}</ScreenMessage>;
  else if (data.topics.length === 0) main = <ScreenMessage>{t("Vektor makna belum tersedia. Klik Buat vektor makna untuk mengirim judul dan abstrak ke penyedia AI. Topik akan ditampilkan setelah proses selesai.")}</ScreenMessage>;
  else {
    main = (
      <div className="sem-list">
        {data.topics.map((tp) => (
          <SemanticCard key={tp.id} topic={tp} name={names.find((n) => n.id === tp.id)} collectionRecent={data.collectionRecentShare} k={k} />
        ))}
      </div>
    );
  }
  return (
    <div className="sem-screen">
      <div className="sem-bar">
        <span className="muted">{t("{n} dokumen dikelompokkan menurut makna abstrak", { n: formatInt(data?.documents ?? 0) })}{pending ? ` · ${t("{n} belum memiliki vektor", { n: formatInt(pending) })}` : ""}</span>
        <label className="muted">
          {t("Jumlah topik")}{" "}
          <select className="input" value={k} onChange={(e) => setK(Number(e.target.value))}>
            {KS.map((n) => <option key={n} value={n}>{n === 0 ? t("Otomatis") : n}</option>)}
          </select>
        </label>
        <button type="button" className="btn" disabled={!desktop || noVectors || busy !== null || pending === 0} onClick={() => void act("embed")}>
          {busy === "embed" ? t("Mengirim ke penyedia AI...") : t("Buat vektor makna")}
        </button>
        <button type="button" className="btn btn-primary" disabled={!desktop || busy !== null || !data?.topics.length} onClick={() => void act("name")}>
          {busy === "name" ? t("Menamai...") : t("Beri nama dengan AI")}
        </button>
      </div>
      {note && data ? <p className={note.error ? "refs-error" : "muted"} role="status">{note.text}</p> : null}
      {!desktop ? <div className="notice">{t("Pratinjau browser: topik di halaman ini adalah data contoh.")}</div> : null}
      {main}
    </div>
  );
}
