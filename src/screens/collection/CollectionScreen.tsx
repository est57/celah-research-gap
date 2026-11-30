import { useState } from "react";
import { Tabs, type TabDef } from "../../components/shell/Tabs";
import type { CollectionStats } from "../../lib/types";
import { CollectionMain } from "./CollectionMain";
import { QualityView } from "./QualityView";
import { DuplicatesView } from "./DuplicatesView";
import { FilterView } from "./FilterView";
import { ExportView } from "./ExportView";
import { ScreeningView } from "./ScreeningView";
import { WatchView } from "./WatchView";
import { t, tk } from "../../i18n";

export type CollectionTab = "collection" | "watch" | "quality" | "duplicates" | "screening" | "filter" | "export";
type TabId = CollectionTab;

const TABS: TabDef<TabId>[] = [
  { id: "collection", label: tk("Koleksi") },
  { id: "watch", label: tk("Pantau topik") },
  { id: "quality", label: tk("Kualitas metadata") },
  { id: "duplicates", label: tk("Duplikat") },
  { id: "screening", label: tk("Skrining") },
  { id: "filter", label: tk("Filter analisis") },
  { id: "export", label: tk("Ekspor & cadangan") },
];

interface Props {
  stats: CollectionStats;
  statsError: string | null;
  onChanged: () => Promise<void>;
  initialTab?: CollectionTab;
  /** Prefilled document filter, from the title-bar search. */
  initialQuery?: string;
}

export function CollectionScreen({ stats, statsError, onChanged, initialTab = "collection", initialQuery = "" }: Props) {
  const [tab, setTab] = useState<TabId>(initialTab);
  const changed = () => void onChanged();

  return (
    <>
      <Tabs label="Data" tabs={TABS.map((d) => ({ ...d, label: t(d.label) }))} active={tab} onChange={setTab} />
      {tab === "quality" ? (
        <QualityView version={stats.total} />
      ) : tab === "filter" ? (
        <FilterView version={stats.total} onApplied={changed} />
      ) : tab === "export" ? (
        <ExportView stats={stats} onChanged={changed} />
      ) : tab === "watch" ? (
        <WatchView onChanged={changed} />
      ) : tab === "screening" ? (
        <ScreeningView onChanged={changed} />
      ) : tab === "duplicates" ? (
        <DuplicatesView version={stats.total} onMerged={changed} />
      ) : (
        <CollectionMain stats={stats} statsError={statsError} onChanged={changed} initialQuery={initialQuery} />
      )}
    </>
  );
}
