import { useEffect, useRef, useState, useSyncExternalStore, type ChangeEvent } from "react";
import { t } from "../../i18n";
import { isDesktop } from "../../lib/api";
import { attachPdfText, documentPdf, removePdf, type LoadedPdf, type PdfInfo } from "../../lib/apiPdf";
import { emitDataChanged } from "../../lib/dataEvents";
import { clearPdfAi, onPdfAi, pdfAiRun } from "../../lib/pdfAiRun";
import { PdfAi } from "./PdfAi";
import { PdfFindings } from "./PdfFindings";

const message = (e: unknown) => (e instanceof Error ? e.message : String(e));

/** Attaches a document's PDF and lists its sentences on limitations and open questions. */
export function PdfPanel({ id, title }: { id: number; title: string }) {
  const [info, setInfo] = useState<PdfInfo | null>(null);
  const [busy, setBusy] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [loaded, setLoaded] = useState<LoadedPdf | null>(null);
  const [confirming, setConfirming] = useState(false);
  const run = useSyncExternalStore(onPdfAi, pdfAiRun);
  const outcome = run?.id === id ? run.outcome : null;
  const locked = busy !== null || (run?.id === id && run.busy);
  const input = useRef<HTMLInputElement>(null);

  useEffect(() => {
    let current = true;
    const load = async () => {
      if (isDesktop()) return documentPdf(id);
      return import.meta.env.DEV && id === 1 ? (await import("../../dev/samplePdf")).SAMPLE_PDF : null;
    };
    load().then((i) => current && setInfo(i)).catch((e: unknown) => current && setError(message(e)));
    return () => {
      current = false;
    };
  }, [id, outcome]);

  const read = async (file: File): Promise<LoadedPdf | null> => {
    setError(null);
    setBusy(t("Membaca PDF..."));
    try {
      const { readPdf } = await import("../../lib/pdfRead");
      const pages = await readPdf(file, (n, total) => setBusy(t("Membaca halaman {n} dari {total}...", { n, total })));
      const pdf = { name: file.name, pages };
      setLoaded(pdf);
      return pdf;
    } catch (err) {
      setError(message(err));
      return null;
    } finally {
      setBusy(null);
    }
  };

  const attach = async (e: ChangeEvent<HTMLInputElement>) => {
    const file = e.target.files?.[0];
    // Cleared so the same file can be chosen again.
    e.target.value = "";
    const pdf = file ? await read(file) : null;
    if (!pdf) return;
    if (!isDesktop()) return setError(t("Pratinjau browser: {n} halaman terbaca, tetapi tidak disimpan.", { n: pdf.pages.length }));
    try {
      setInfo(await attachPdfText(id, title, pdf.name, pdf.pages));
      if (outcome) clearPdfAi();
      emitDataChanged();
    } catch (err) {
      setError(message(err));
    }
  };

  const remove = async () => {
    setConfirming(false);
    if (!isDesktop()) return;
    try {
      await removePdf(id);
      setInfo(null);
      setLoaded(null);
      if (outcome) clearPdfAi();
      setError(null);
      emitDataChanged();
    } catch (err) {
      setError(message(err));
    }
  };

  return (
    <section className="pdf-panel" aria-label={t("PDF artikel")}>
      <div className="pdf-head">
        <strong>{t("PDF artikel")}</strong>
        <input ref={input} type="file" accept="application/pdf,.pdf" hidden onChange={(e) => void attach(e)} />
        <button type="button" className="btn" disabled={locked} onClick={() => input.current?.click()}>
          {info ? t("Ganti PDF") : t("Lampirkan PDF")}
        </button>
        {info ? <button type="button" className="btn" disabled={locked || confirming} onClick={() => (info.ai ? setConfirming(true) : void remove())}>{t("Lepas")}</button> : null}
      </div>
      {confirming ? (
        <div className="notice confirm-row" role="alertdialog" aria-label={t("Konfirmasi lepas PDF")}>
          <span>{t("Lepas PDF ini? Isian matriks dan kutipan yang dibaca AI ikut dihapus. Isian yang Anda tulis tetap ada.")}</span>
          <button type="button" className="btn" onClick={() => setConfirming(false)}>{t("Batal")}</button>
          <button type="button" className="btn btn-danger" onClick={() => void remove()}>{t("Lepas")}</button>
        </div>
      ) : null}
      {busy ? <span className="muted" role="status">{busy}</span> : null}
      {error ? <span className="refs-error" role="alert">{error}</span> : null}
      {info ? (
        <>
          <span className="muted pdf-file">{t("{file}, {n} halaman", { file: info.fileName, n: info.pages })}</span>
          {!info.titleFound ? (
            <div className="notice">{t("Judul dokumen ini tidak ditemukan di halaman awal PDF. Pastikan berkasnya benar.")}</div>
          ) : null}
          <PdfFindings info={info} />
        </>
      ) : null}
      {!info && !busy ? (
        <span className="muted">{t("Celah mencari kalimat keterbatasan dan saran penelitian lanjutan beserta halamannya. PDF dibaca di komputer ini dan hanya kutipannya yang disimpan. Teksnya tidak dikirim ke mana pun, kecuali bila Anda memakai Baca dengan AI.")}</span>
      ) : null}
      <PdfAi id={id} info={info} loaded={loaded} disabled={locked} onRead={read} onCancel={() => setLoaded(null)} />
    </section>
  );
}
