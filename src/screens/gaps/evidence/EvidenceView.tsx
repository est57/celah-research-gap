import { useState } from "react";
import { ScreenMessage } from "../../../components/ScreenMessage";
import { useEvidence } from "../../../hooks/useEvidence";
import { t } from "../../../i18n";
import type { EvidenceAxis, Pick } from "../../../lib/apiEvidence";
import { AxisEditor } from "./AxisEditor";
import { AxisPicker } from "./AxisPicker";
import { EvidenceAi } from "./EvidenceAi";
import { EvidenceCoverage } from "./EvidenceCoverage";
import { EvidenceDocs } from "./EvidenceDocs";
import { EvidenceExport } from "./EvidenceExport";
import { EvidenceTable } from "./EvidenceTable";
import { EvidenceTemplates } from "./EvidenceTemplates";

/** What the side of the page shows: nothing, the templates, or the form of one axis. */
type Panel = "add" | { axis: EvidenceAxis | null } | null;

interface Props {
  version: number;
  /** Opens a gap in Gap Explorer. */
  onOpen: (key: string) => void;
  /** Gap candidates changed (a cell was saved or removed). */
  onChanged: () => void;
}

/** Peta bukti: which combinations of two aspects the collection rarely covers. */
export function EvidenceView({ version, onOpen, onChanged }: Props) {
  const { setup, row, col, within, limit, map, error, sample, choose, reload, rev } = useEvidence(version);
  const [panel, setPanel] = useState<Panel>(null);
  const [pick, setPick] = useState<Pick | null>(null);
  const closed = () => { setPanel(null); setPick(null); reload(); };

  if (!setup) return <ScreenMessage>{error ? <span role="alert">{error}</span> : t("Memuat peta bukti...")}</ScreenMessage>;
  return (
    <div className="year-page">
      {sample ? <div className="notice">{t("Pratinjau browser: angka di halaman ini adalah data contoh.")}</div> : null}
      <section className="pnl">
        <div className="ph">{t("Peta bukti")}</div>
        <div className="ev-body">
          <p className="muted ev-intro">
            {t("Peta ini menyilangkan dua aspek penelitian, misalnya metode dan lokasi, untuk menunjukkan gabungan yang jarang diteliti. Kategori dibaca dari judul dan abstrak sebagai draf, dan dapat Anda perbaiki.")}
          </p>
          <AxisPicker axes={setup.axes} row={row} col={col} within={within} onLimit={(id) => { setPick(null); limit(id); }} onChoose={(r, c) => { setPick(null); choose(r, c); }}
            onEdit={(axis) => setPanel({ axis })} onAdd={() => setPanel("add")} />
        </div>
      </section>
      {panel === "add" || (setup.axes.length < 2 && panel === null) ? (
        <EvidenceTemplates templates={setup.templates} axes={setup.axes} onDone={closed}
          onOwn={() => setPanel({ axis: null })} onClose={setup.axes.length >= 2 ? () => setPanel(null) : undefined} />
      ) : null}
      {panel && panel !== "add" ? <AxisEditor key={panel.axis?.id ?? "new"} axis={panel.axis} onDone={closed} onClose={() => setPanel(null)} /> : null}
      {error ? <div className="notice" role="alert">{error}</div> : null}
      {row && col && map ? (
        <>
          <section className="pnl">
            <div className="ph">
              {t("{a} dan {b}", { a: row.name, b: col.name })}
              <EvidenceExport map={map} row={row} col={col} within={within} axes={setup.axes} />
            </div>
            <div className="ev-body">
              <EvidenceCoverage map={map} row={row} col={col} onUnread={() => setPick({ kind: "unread" })} />
              <EvidenceAi key={`${row.id}-${col.id}-${within}`} map={map} row={row} col={col} within={within} onChanged={() => { reload(); onChanged(); }} onReview={() => setPick({ kind: "ai" })} />
              <EvidenceTable map={map} row={row} col={col} pick={pick} onPick={setPick} />
            </div>
          </section>
          {pick ? <EvidenceDocs key={JSON.stringify([row.id, col.id, within, pick])} row={row} col={col} map={map} pick={pick} within={within} topic={setup.topic}
            rev={rev} onChanged={reload} onClose={() => setPick(null)} onOpen={onOpen} onGaps={onChanged} /> : null}
        </>
      ) : null}
      {row && col && !map && !error ? <ScreenMessage>{t("Membaca kategori dari judul dan abstrak...")}</ScreenMessage> : null}
    </div>
  );
}
