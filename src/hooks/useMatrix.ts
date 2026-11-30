import { useCallback, useEffect, useState } from "react";
import { isDesktop } from "../lib/api";
import { literatureMatrix, type MatrixPage } from "../lib/apiMatrix";

// The DEV check sits on the import itself so production builds drop the sample module entirely.
const sample = import.meta.env.DEV ? () => import("../dev/sampleMatrix").then((m) => m.SAMPLE_MATRIX) : null;

/** One page of the literature matrix; reloads when the query, page or collection changes. */
export function useMatrix(version: number, query: string, page: number, size: number) {
  const [data, setData] = useState<MatrixPage | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [loading, setLoading] = useState(false);
  const desktop = isDesktop();

  const load = useCallback(() => {
    setLoading(true);
    const get = desktop ? literatureMatrix(query, page * size, size) : (sample?.() ?? Promise.resolve({ total: 0, rows: [] }));
    get.then((d) => { setData(d); setError(null); })
      .catch((e: unknown) => setError(e instanceof Error ? e.message : String(e)))
      .finally(() => setLoading(false));
  }, [desktop, query, page, size]);

  useEffect(load, [load, version]);
  return { data, error, loading, sample: !desktop, reload: load };
}
