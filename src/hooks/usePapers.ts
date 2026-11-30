import { useCallback, useEffect, useState } from "react";
import { isDesktop, listPapers } from "../lib/api";
import type { PaperPage } from "../lib/types";

/** Rows per page offered in the document table; the backend accepts up to 200. */
export const PAGE_SIZES = [50, 100, 200] as const;
const SIZE_KEY = "celah.pageSize";

/** The rows-per-page choice, remembered on this device. */
export function usePageSize(): [number, (n: number) => void] {
  const [size, setSize] = useState<number>(() => {
    try {
      const n = Number(localStorage.getItem(SIZE_KEY));
      return (PAGE_SIZES as readonly number[]).includes(n) ? n : PAGE_SIZES[0];
    } catch {
      return PAGE_SIZES[0];
    }
  });
  const choose = (n: number) => {
    setSize(n);
    try {
      localStorage.setItem(SIZE_KEY, String(n));
    } catch {
      // Storage can be unavailable; the choice still applies for this session.
    }
  };
  return [size, choose];
}

// The DEV check sits on the import itself so production builds drop the sample module entirely.
const sample = import.meta.env.DEV ? () => import("../dev/samplePapers") : null;

// Loads one page of papers. `version` changes whenever the collection changes.
export function usePapers(filter: string, page: number, version: number, size: number, tag: string | null = null) {
  const [data, setData] = useState<PaperPage>({ items: [], total: 0 });
  const [error, setError] = useState<string | null>(null);
  const [loading, setLoading] = useState(false);

  const load = useCallback(async () => {
    if (!isDesktop()) {
      if (sample) setData((await sample()).samplePapers(filter, tag));
      return;
    }
    setLoading(true);
    try {
      const trimmed = filter.trim();
      const res = await listPapers({
        filter: trimmed.length ? trimmed : null,
        tag,
        limit: size,
        offset: page * size,
      });
      setData(res);
      setError(null);
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    } finally {
      setLoading(false);
    }
  }, [filter, page, size, tag]);

  useEffect(() => {
    const t = window.setTimeout(() => void load(), 200);
    return () => window.clearTimeout(t);
  }, [load, version]);

  return { data, error, loading };
}
