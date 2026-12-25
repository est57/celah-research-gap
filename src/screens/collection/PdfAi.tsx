import { useRef, useState, useSyncExternalStore, type ChangeEvent } from "react";
import { t } from "../../i18n";
import { isDesktop } from "../../lib/api";
import { pdfAiPreview, type LoadedPdf, type PdfAiPreview, type PdfInfo } from "../../lib/apiPdf";
import { onPdfAi, pdfAiRun, startPdfAi } from "../../lib/pdfAiRun";
import { PdfAiConsent } from "./PdfAiConsent";
import { PdfAiResult } from "./PdfAiResult";

interface Props {
  id: number;
  info: PdfInfo | null;
  /** The file read last in this panel, so it need not be chosen again. */
  loaded: LoadedPdf | null;
  /** While the panel reads or attaches a file. */
  disabled: boolean;
  onRead: (file: File) => Promise<LoadedPdf | null>;
  /** Forgets the file, so the next click asks for one again. */
  onCancel: () => void;
}

const samplePreview = import.meta.env.DEV ? () => import("../../dev/samplePdf").then((m) => m.SAMPLE_PREVIEW) : null;

/** Reads the article with AI, after showing what is sent and to whom. */
export function PdfAi({ id, info, loaded, disabled, onRead, onCancel }: Props) {
  const [asked, setAsk] = useState<{ pdf: LoadedPdf; preview: PdfAiPreview } | null>(null);
  // Another file chosen meanwhile withdraws the question.
  const ask = asked?.pdf === loaded ? asked : null;
  const [error, setError] = useState<string | null>(null);
  const input = useRef<HTMLInputElement>(null);
  const run = useSyncExternalStore(onPdfAi, pdfAiRun);
  const mine = run?.id === id ? run : null;
  const done = mine?.outcome;

  const prepare = async (pdf: LoadedPdf | null) => {
    if (!pdf) return;
    setError(null);
    try {
      const preview = isDesktop() ? await pdfAiPreview(id, pdf.pages) : await samplePreview?.();
      if (preview) setAsk({ pdf, preview });
    } catch (e) {
      setError(e instanceof Error ? e.message : String(e));
    }
  };
  const choose = (e: ChangeEvent<HTMLInputElement>) => {
    const file = e.target.files?.[0];
    e.target.value = "";
    if (file) void onRead(file).then(prepare);
  };
  const send = () => {
    if (!ask) return;
    setAsk(null);
    if (!isDesktop()) return setError(t("Pratinjau browser: AI hanya dapat dipakai di aplikasi desktop."));
    void startPdfAi(id, ask.pdf, ask.preview.provider);
  };

  return (
    <div className="pdf-ai">
      <input ref={input} type="file" accept="application/pdf,.pdf" hidden onChange={choose} />
      {ask ? <PdfAiConsent file={ask.pdf.name} total={ask.pdf.pages.length} preview={ask.preview} onSend={send} onCancel={onCancel} /> : (
        <div className="pdf-ai-start">
          <button type="button" className="btn" disabled={disabled || run?.busy} onClick={() => (loaded ? void prepare(loaded) : input.current?.click())}>
            {info?.ai ? t("Baca ulang dengan AI") : t("Baca dengan AI")}
          </button>
          {run?.busy ? null : (
            <span className="muted">
              {loaded ? t("Mengisi matriks literatur dari teks lengkap.") : t("Mengisi matriks literatur dari teks lengkap. Pilih berkas PDF-nya; Celah tidak menyimpan isi PDF.")}
            </span>
          )}
        </div>
      )}
      {run?.busy ? <span className="muted" role="status">{mine ? t("AI sedang membaca artikel ini. Prosesnya dapat memerlukan beberapa menit.") : t("AI sedang membaca artikel lain.")}</span> : null}
      {error ?? mine?.error ? <span className="refs-error" role="alert">{error ?? mine?.error}</span> : null}
      {done ? <PdfAiResult outcome={done} /> : null}
    </div>
  );
}
