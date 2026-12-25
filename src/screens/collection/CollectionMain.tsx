import { useEffect, useState } from "react";
import { usePageSize, usePapers } from "../../hooks/usePapers";
import { t } from "../../i18n";
import { isDesktop } from "../../lib/api";
import { documentTags, type TagCount } from "../../lib/apiNotes";
import { onDataChanged } from "../../lib/dataEvents";
import { formatInt } from "../../lib/format";
import type { CollectionStats, PaperRow } from "../../lib/types";
import { DeleteBar } from "./DeleteBar";
import { DocumentDetail } from "./DocumentDetail";
import { DocumentTable } from "./DocumentTable";
import { FileImport } from "./FileImport";
import { MetadataPanel } from "./MetadataPanel";
import { NumText } from "./NumText";
import { OriginRemove } from "./OriginRemove";
import { OriginSummary } from "./OriginSummary";
import { PdfBatch } from "./PdfBatch";
import { SearchForm } from "./SearchForm";

interface Props {
  stats: CollectionStats;
  statsError: string | null;
  onChanged: () => void;
  initialQuery: string;
}

const SAMPLE_TAGS: TagCount[] = [{ tag: "bab 2", n: 2 }, { tag: "sudah dibaca", n: 1 }];

/** Koleksi tab: search and import, the document table, and the metadata or document panel. */
export function CollectionMain({ stats, statsError, onChanged, initialQuery }: Props) {
  const [filter, setFilter] = useState(initialQuery);
  const [tag, setTag] = useState<string | null>(null);
  const [page, setPage] = useState(0);
  const [version, setVersion] = useState(0);
  const [size, setSize] = usePageSize();
  const papers = usePapers(filter, page, version, size, tag);
  const [selected, setSelected] = useState<Set<number>>(new Set());
  const [removed, setRemoved] = useState<number | null>(null);
  const [open, setOpen] = useState<PaperRow | null>(null);
  const [tags, setTags] = useState<TagCount[]>([]);
  useEffect(() => {
    if (!isDesktop()) return setTags(import.meta.env.DEV ? SAMPLE_TAGS : []);
    documentTags().then(setTags).catch(() => setTags([]));
  }, [version]);
  // Background checks (retractions) change what the rows show.
  useEffect(() => onDataChanged(() => setVersion((v) => v + 1)), []);

  const reload = () => {
    setVersion((v) => v + 1);
    onChanged();
  };
  const select = (ids: number[], on: boolean) =>
    setSelected((prev) => {
      const next = new Set(prev);
      ids.forEach((id) => (on ? next.add(id) : next.delete(id)));
      return next;
    });
  const deleted = (n: number) => {
    setSelected(new Set());
    setRemoved(n);
    setOpen(null);
    reload();
  };

  return (
    <div className="screen">
      <section className="screen-main">
        {!isDesktop() ? (
          <div className="notice" style={{ margin: "12px 16px 0" }}>
            {t("Anda membuka pratinjau di browser. Pencarian dan penyimpanan hanya berjalan di aplikasi desktop.")}
          </div>
        ) : null}
        <div className="import-panel">
          <div style={{ display: "flex", alignItems: "baseline", gap: 10, flexWrap: "wrap" }}>
            <strong>{t("Sumber impor")}</strong>
            <span className="muted">{t("{n} dokumen unik di koleksi", { n: formatInt(stats.total) })}</span>
          </div>
          <SearchForm onImported={reload} />
          <FileImport onImported={reload} />
          <PdfBatch />
          <OriginSummary origins={stats.origins} total={stats.total} />
          <OriginRemove origins={stats.origins} onDeleted={deleted} />
        </div>
        <div className="toolbar">
          <label htmlFor="doc-filter" className="sr-only">{t("Saring dokumen")}</label>
          <input id="doc-filter" className="input" type="search" maxLength={200} placeholder={t("Saring judul, penulis, kata kunci")}
            style={{ width: "min(280px, 100%)" }} value={filter} onChange={(e) => (setFilter(e.target.value), setPage(0))} />
          {tags.length ? (
            <select className="input" aria-label={t("Saring menurut tag")} value={tag ?? ""} onChange={(e) => (setTag(e.target.value || null), setPage(0))}>
              <option value="">{t("Semua tag")}</option>
              {tags.map((x) => <option key={x.tag} value={x.tag}>{`${x.tag} (${formatInt(x.n)})`}</option>)}
            </select>
          ) : null}
          <span className="spacer muted">
            <NumText text={t("Menampilkan {shown} dari {total}")} vars={{ shown: formatInt(papers.data.items.length), total: formatInt(papers.data.total) }} />
          </span>
        </div>
        {removed !== null ? (
          <div className="notice removed-note" role="status">
            {t("{n} dokumen dihapus dari koleksi.", { n: formatInt(removed) })}
            <button type="button" className="btn" onClick={() => setRemoved(null)}>{t("Tutup")}</button>
          </div>
        ) : null}
        <DeleteBar selected={selected} onClear={() => setSelected(new Set())} onDeleted={deleted} />
        <DocumentTable data={papers.data} page={page} size={size} onSize={(n) => (setSize(n), setPage(0))} loading={papers.loading}
          error={papers.error} onPage={setPage} selected={selected} onSelect={select} openId={open?.id ?? null} onOpen={setOpen} />
      </section>
      {open ? <DocumentDetail row={open} tags={tags} onClose={() => setOpen(null)} onSaved={() => setVersion((v) => v + 1)} />
        : <MetadataPanel stats={stats} error={statsError} />}
    </div>
  );
}
