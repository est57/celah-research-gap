import type { SemanticTopic, TopicName } from "../../lib/apiAi";
import { formatInt, formatPct } from "../../lib/format";
import { t } from "../../i18n";
import { TopicDraft } from "./TopicDraft";
import { ConflictsPanel } from "./ConflictsPanel";

interface Props {
  topic: SemanticTopic;
  name: TopicName | undefined;
  collectionRecent: number;
  /** Number of topics asked for (0 = automatic), so the draft uses the same grouping. */
  k: number;
}

/** One semantic topic: name or terms, size, how recent it is, and its most typical documents. */
export function SemanticCard({ topic: tp, name, collectionRecent, k }: Props) {
  // Clearly newer than the collection: a candidate direction worth a closer look.
  const rising = tp.recentShare > collectionRecent + 0.1;
  const title = name?.name ?? tp.terms.slice(0, 3).join(" · ");
  return (
    <article className="sem-card">
      <div className="sem-head">
        <strong>{name?.name ?? tp.terms.slice(0, 3).join(" · ")}</strong>
        {rising ? <span className="sem-rising">{t("Sedang naik")}</span> : null}
        <span className="muted num">{t("{n} dokumen", { n: formatInt(tp.size) })}</span>
      </div>
      {name?.summary ? <p className="sem-summary">{name.summary}</p> : null}
      <div className="own-terms">{tp.terms.map((x) => <span key={x} className="own-term">{x}</span>)}</div>
      <p className="muted sem-recent">
        {t("{own} dokumennya terbit dalam 3 tahun terakhir (koleksi: {all})", { own: formatPct(Math.round(tp.recentShare * 1000), 1000), all: formatPct(Math.round(collectionRecent * 1000), 1000) })}
      </p>
      <ul className="sem-samples">
        {tp.samples.map((s) => <li key={s.paperId}>{s.title} <span className="muted">{s.year ?? ""}</span></li>)}
      </ul>
      <TopicDraft k={k} topic={tp.id} title={title} />
      <ConflictsPanel k={k} topic={tp.id} title={title} />
    </article>
  );
}
