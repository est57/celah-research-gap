import { useEffect, useState } from "react";
import { TitleBar } from "./components/shell/TitleBar";
import { NavSidebar } from "./components/shell/NavSidebar";
import { StatusBar } from "./components/shell/StatusBar";
import { UpdatePrompt } from "./components/shell/UpdatePrompt";
import { useCollectionStats } from "./hooks/useCollectionStats";
import { useApiKey } from "./hooks/useApiKey";
import { useAutoMetadata } from "./hooks/useAutoMetadata";
import { useAutoRetractions } from "./hooks/useAutoRetractions";
import { useWatchEvents } from "./hooks/useWatchEvents";
import { useDisplay } from "./hooks/useDisplay";
import type { Jump } from "./lib/commands";
import type { ScreenId } from "./nav";
import { Routes, type JumpState } from "./Routes";
import { getLang, onLangChange } from "./i18n";
import { onDataChanged } from "./lib/dataEvents";
import { forgetPdfWork } from "./lib/pdfReset";

export function App() {
  const [screen, setScreen] = useState<ScreenId>("workflow");
  const [jump, setJump] = useState<JumpState>({ n: 0 });
  const [navOpen, setNavOpen] = useState(false);
  const { stats, error, loading, refresh } = useCollectionStats();
  const openalexKey = useApiKey("openalex");
  const s2Key = useApiKey("semantic_scholar");
  const ncbiKey = useApiKey("ncbi");
  const display = useDisplay();
  const metaNote = useAutoMetadata(stats.total, refresh);
  const retractNote = useAutoRetractions(stats.total);
  const watchNote = useWatchEvents(refresh);
  // A language switch remounts the shell so every text is read again; the screen state above stays.
  const [lang, setLang] = useState(getLang);
  useEffect(() => onLangChange(setLang), []);
  useEffect(() => onDataChanged(() => void refresh()), [refresh]);

  // Bumped on every stats refresh (imports, merges, filter changes) so analyses reload;
  // 0 means no document passes into the analyses.
  const [rev, setRev] = useState(1);
  useEffect(() => setRev((r) => r + 1), [stats]);
  const version = stats.analyzed > 0 ? rev : 0;

  /** Every navigation goes through here: sidebar, filter chip and title-bar search. */
  const go = (j: Jump) => {
    setScreen(j.screen);
    setJump((prev) => ({ tab: j.tab, query: j.query, n: prev.n + 1 }));
    setNavOpen(false);
  };
  const select = (id: ScreenId) => go({ screen: id });

  return (
    <div className="app" key={lang}>
      <TitleBar
        navOpen={navOpen}
        onToggleNav={() => setNavOpen((v) => !v)}
        onRefresh={() => void refresh()}
        busy={loading}
        onExport={() => select("report")}
        filter={stats.filtered ? { analyzed: stats.analyzed, total: stats.total } : null}
        onFilter={() => go({ screen: "collection", tab: "filter" })}
        onJump={go}
        onProjectSwitched={() => {
          forgetPdfWork();
          void refresh();
          go({ screen: "workflow" });
        }}
      />
      <div className="body">
        <NavSidebar
          active={screen}
          total={stats.total}
          open={navOpen}
          onSelect={select}
          onClose={() => setNavOpen(false)}
        />
        <main className="main">
          <Routes screen={screen} jump={jump} version={version} stats={stats} statsError={error} refresh={refresh}
            select={select} go={go} display={display} keys={{ openalex: openalexKey, semanticScholar: s2Key, ncbi: ncbiKey }} />
        </main>
      </div>
      <StatusBar
        total={stats.total}
        analyzed={stats.filtered ? stats.analyzed : null}
        sources={stats.origins.map((o) => o.origin)}
        keyConfigured={openalexKey.status.configured}
        note={metaNote ?? retractNote ?? watchNote}
      />
      <UpdatePrompt />
    </div>
  );
}
