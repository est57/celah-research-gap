import { useEffect, useState, type ReactNode } from "react";
import { ScreenMessage } from "../../components/ScreenMessage";
import { Tabs, type TabDef } from "../../components/shell/Tabs";
import { useDesktopData } from "../../hooks/useDesktopData";
import { workflowStatus } from "../../lib/apiEntities";
import type { Jump } from "../../lib/commands";
import { STATE_LABEL, steps, type StepMark as Mark } from "../../lib/workflow";
import { StepMark } from "./StepMark";
import { Welcome } from "./Welcome";
import { t, tk } from "../../i18n";

// The DEV check sits on the import itself so production builds drop the sample module entirely.
const sample = import.meta.env.DEV ? () => import("../../dev/sampleWorkflow").then((m) => m.SAMPLE_WORKFLOW) : null;

const TABS: TabDef<"steps">[] = [{ id: "steps", label: tk("Langkah penelitian") }];

/** Home screen: the research workflow, where the project stands, and where to go next. */
export function WorkflowScreen({ version, onJump }: { version: number; onJump: (j: Jump) => void }) {
  const { data, sample: isSample, error, loading } = useDesktopData(workflowStatus, sample, version);
  const [marks, setMarks] = useState<Mark[]>([]);
  useEffect(() => setMarks(data?.marks ?? []), [data]);
  const saved = (m: Mark) => setMarks((all) => [...all.filter((x) => x.step !== m.step), ...(m.done || m.note ? [m] : [])]);
  let body: ReactNode;
  if (error) body = <ScreenMessage><span role="alert">{error}</span></ScreenMessage>;
  else if (!data) body = <ScreenMessage>{loading ? t("Memeriksa kemajuan proyek...") : ""}</ScreenMessage>;
  else {
    // A step marked done by hand counts as done, whatever the counts say.
    const list = steps(data).map((s, i) => ({ ...s, state: marks.find((m) => m.step === i)?.done ? ("done" as const) : s.state, manual: marks.find((m) => m.step === i)?.done ?? false }));
    const next = list.findIndex((s) => s.state === "todo" || s.state === "attention");
    body = (
      <div className="year-page">
        {isSample ? <div className="notice">{t("Pratinjau browser: angka di halaman ini adalah data contoh.")}</div> : null}
        <div className="wf-head">
          <h1>{t("Alur kerja penelitian")}</h1>
          <p className="muted">{next >= 0 ? t("Langkah berikutnya: {step}.", { step: list[next].title.toLowerCase() }) : t("Semua langkah sudah berjalan. Perbarui laporan bila ada celah baru yang diterima.")}</p>
        </div>
        {data.documents === 0 ? <Welcome onJump={onJump} /> : null}
        <ol className="wf-steps">
          {list.map((s, i) => (
            // The whole card opens the step's first screen; its own buttons keep their targets.
            <li key={s.title} className="pnl wf-step" data-state={s.state} data-next={i === next}
              onClick={(e) => !(e.target as HTMLElement).closest("button, .wf-mark") && s.actions[0] && onJump(s.actions[0].jump)}>
              <span className="wf-num" aria-hidden="true">{i + 1}</span>
              <div className="wf-body">
                <div className="wf-title">
                  <button type="button" className="wf-open" disabled={!s.actions[0]} onClick={() => s.actions[0] && onJump(s.actions[0].jump)}>{s.title}</button>
                  <span className="wf-chip" data-state={s.state}>{s.manual ? t("Selesai (ditandai)") : t(STATE_LABEL[s.state])}</span>
                </div>
                <p className="muted">{s.text}</p>
                {s.facts.length ? <p className="wf-facts">{s.facts.join(" · ")}</p> : null}
                <div className="wf-actions">
                  {s.actions.map((a) => <button key={a.label} type="button" className="btn" onClick={() => onJump(a.jump)}>{a.label}</button>)}
                </div>
                <StepMark step={i} mark={marks.find((m) => m.step === i)} onSaved={saved} />
              </div>
            </li>
          ))}
        </ol>
      </div>
    );
  }
  return (
    <>
      <Tabs label={t("Alur kerja")} tabs={TABS} active="steps" onChange={() => undefined} />
      {body}
    </>
  );
}
