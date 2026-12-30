import { useMemo, useState, type ReactNode } from "react";
import { DataGap } from "../../components/DataGap";
import { EmptyCollection, ScreenMessage } from "../../components/ScreenMessage";
import { Tabs, type TabDef } from "../../components/shell/Tabs";
import { useGaps } from "../../hooks/useGaps";
import { t, tk } from "../../i18n";
import type { ScreenId } from "../../nav";
import { GapDetail } from "./GapDetail";
import { GapListPane, type KindFilter, type SortBy } from "./GapListPane";
import { ReviewPanel } from "./ReviewPanel";
import { AnchorNote } from "./AnchorNote";
import { HistoryView } from "./HistoryView";
import { IdeaView } from "./IdeaView";
import { EvidenceView } from "./evidence/EvidenceView";

export type GapsTab = "explorer" | "evidence" | "idea" | "history";

const TABS: TabDef<GapsTab>[] = [
  { id: "explorer", label: tk("Kandidat celah") },
  { id: "evidence", label: tk("Peta bukti") },
  { id: "idea", label: tk("Uji ide celah") },
  { id: "history", label: tk("Riwayat review") },
];

interface Props {
  version: number;
  initialTab: GapsTab;
  /** First concept for Uji ide celah, from a jump with a query. */
  initialIdea?: string;
  onNavigate: (screen: ScreenId, tab?: string) => void;
}

export function GapsScreen({ version, initialTab, initialIdea, onNavigate }: Props) {
  const [tab, setTab] = useState<GapsTab>(initialTab);
  const [kind, setKind] = useState<KindFilter>("all");
  const [sort, setSort] = useState<SortBy>("score");
  const [selected, setSelected] = useState<string | null>(null);
  const { data, sample, error, loading, items, review, saveError, verify, verifying, reload } = useGaps(version);

  const shown = useMemo(() => {
    const list = items.filter((g) => kind === "all" || g.kind === kind);
    return sort === "unreviewed" ? [...list].sort((a, b) => Number(a.status !== "") - Number(b.status !== "")) : list;
  }, [items, kind, sort]);
  const current = shown.find((g) => g.key === selected) ?? shown[0];

  const openInExplorer = (key: string) => {
    setKind("all");
    setSelected(key);
    setTab("explorer");
  };

  let body: ReactNode;
  // The history lists stored reviews even when the current analysis has no candidates.
  if (tab === "history") body = <HistoryView version={version} onOpen={openInExplorer} onRemoved={reload} />;
  else if (tab === "evidence") body = <EvidenceView version={version} onOpen={openInExplorer} onChanged={reload} />;
  else if (tab === "idea") body = <IdeaView onOpen={openInExplorer} onChanged={reload} initialA={initialIdea} />;
  else if (error) body = <ScreenMessage><span role="alert">{error}</span></ScreenMessage>;
  else if (!data) body = <ScreenMessage>{loading ? t("Mencari kandidat celah dari semua analisis...") : ""}</ScreenMessage>;
  else if (data.documents === 0) body = <EmptyCollection />;
  else if (items.length === 0) {
    body = (
      <ScreenMessage>
        <strong>{t("Belum ada kandidat celah")}</strong>
        <span className="muted">{t("Diperlukan lebih banyak dokumen yang memiliki kata kunci. Tambahkan dokumen dari OpenAlex atau PubMed, atau impor ekspor Scopus/WoS.")}</span>
        <DataGap need="conceptual" />
      </ScreenMessage>
    );
  } else {
    body = (
      <div className="gaps-wrap">
        <div className="gaps-page">
          <GapListPane gaps={shown} all={items} selected={current?.key ?? null} kind={kind} sort={sort}
            onKind={setKind} onSort={setSort} onSelect={setSelected} />
          <div className="gap-main">
            {sample ? <div className="notice gap-sample">{t("Pratinjau browser: kandidat di halaman ini adalah data contoh.")}</div> : null}
            {data.anchors.length ? <AnchorNote anchors={data.anchors} /> : null}
            {current ? <GapDetail gap={current} onNavigate={onNavigate} /> : null}
          </div>
          {current ? (
            <ReviewPanel gap={current} saveError={saveError} verifying={verifying}
              onReview={(s, n) => void review(current.key, s, n)} onVerify={() => verify([current.key]).then(() => undefined)} />
          ) : null}
        </div>
      </div>
    );
  }

  return (
    <>
      <Tabs label={t("Pencarian celah")} tabs={TABS.map((x) => ({ ...x, label: t(x.label) }))} active={tab} onChange={setTab} />
      {body}
    </>
  );
}
