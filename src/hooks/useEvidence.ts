import { useCallback, useEffect, useState } from "react";
import { isDesktop } from "../lib/api";
import { evidenceMap, evidenceSetup, type EvidenceMapData, type EvidenceSetup } from "../lib/apiEvidence";

// The DEV check sits on the import itself so production builds drop the sample module entirely.
const sample = import.meta.env.DEV ? () => import("../dev/sampleEvidence") : null;
const text = (e: unknown) => (e instanceof Error ? e.message : String(e));

/** Axes of the evidence map, the two chosen ones and their table. */
export function useEvidence(version: number) {
  const [setup, setSetup] = useState<EvidenceSetup | null>(null);
  const [chosen, setChosen] = useState<[number, number] | null>(null);
  const [chosenWithin, setWithin] = useState<number | null>(null);
  const [map, setMap] = useState<EvidenceMapData | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [rev, setRev] = useState(0);
  const desktop = isDesktop();
  const reload = useCallback(() => setRev((r) => r + 1), []);

  useEffect(() => {
    let live = true;
    const get = desktop ? evidenceSetup() : sample?.().then((m) => m.SAMPLE_SETUP);
    get?.then((s) => { if (live) setSetup(s); }).catch((e: unknown) => { if (live) setError(text(e)); });
    return () => { live = false; };
  }, [desktop, version, rev]);

  const axes = setup?.axes ?? [];
  const find = (id: number | undefined) => axes.find((a) => a.id === id);
  // A removed axis falls back to the first one left that the other side does not use.
  const col0 = find(chosen?.[1]);
  const row = find(chosen?.[0]) ?? axes.find((a) => a.id !== col0?.id);
  const col = col0 && col0.id !== row?.id ? col0 : axes.find((a) => a.id !== row?.id);
  const [rowId, colId] = [row?.id, col?.id];

  // The third aspect only limits the table while neither side uses it.
  const third = axes.find((a) => a.id !== rowId && a.id !== colId && a.values.some((v) => v.id === chosenWithin));
  const within = third ? chosenWithin : null;

  useEffect(() => {
    if (rowId === undefined || colId === undefined) return setMap(null);
    let live = true;
    const get = desktop ? evidenceMap(rowId, colId, within) : sample?.().then((m) => m.sampleMap(rowId, colId, within));
    get?.then((m) => { if (live) { setMap(m); setError(null); } }).catch((e: unknown) => { if (live) { setMap(null); setError(text(e)); } });
    return () => { live = false; };
    // The setup is a dependency because its categories shape the table.
  }, [desktop, rowId, colId, within, setup]);

  // A table of other axes must not be drawn under the new headings while the next one loads.
  const fits = map && row && col && map.cells.length === row.values.length && map.cells.every((r) => r.length === col.values.length);
  const choose = (r: number, c: number) => { setMap(null); setChosen([r, c]); };
  const limit = (id: number | null) => { setMap(null); setWithin(id); };
  return { setup, row, col, within, limit, map: fits ? map : null, error, sample: !desktop, choose, reload, rev };
}
