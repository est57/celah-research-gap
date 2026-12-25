import { useState } from "react";
import { AgreementResult } from "../../components/AgreementResult";
import { useDesktopData } from "../../hooks/useDesktopData";
import { t } from "../../i18n";
import { isDesktop } from "../../lib/api";
import { dualOpen, dualResolve, dualReturn, dualSend, dualState, type DualState } from "../../lib/apiDual";
import { formatInt } from "../../lib/format";
import { DualConflicts } from "./DualConflicts";
import { DualSend } from "./DualSend";

// The DEV check sits on the import itself so production builds drop the sample module entirely.
const sample = import.meta.env.DEV ? () => import("../../dev/sampleDual").then((m) => m.SAMPLE_DUAL) : null;

function progress(s: DualState): string {
  const n = { done: formatInt(s.done), total: formatInt(s.total), received: formatInt(s.received) };
  if (s.role === "second") return t("{done} dari {total} dokumen sudah Anda saring", n);
  if (s.role === "first") return t("Anda {done}, rekan {received} dari {total} dokumen", n);
  return "";
}

/** Screening by two researchers: sending, returning, agreement and differences. */
export function DualPanel({ version, empty, onChanged }: { version: string; empty: boolean; onChanged: () => void }) {
  const [runs, setRuns] = useState(0);
  const [busy, setBusy] = useState(false);
  const [note, setNote] = useState<{ text: string; error: boolean } | null>(null);
  const { data: s, error } = useDesktopData(dualState, sample, `${version}:${runs}`);
  const off = busy || !isDesktop();

  /** Runs one step; `task` returns the message to show, or null when nothing happened. */
  const run = async (task: () => Promise<string | null>) => {
    setBusy(true);
    setNote(null);
    try {
      const text = await task();
      if (text !== null) onChanged();
      setNote(text ? { text, error: false } : null);
    } catch (e) {
      setNote({ text: e instanceof Error ? e.message : String(e), error: true });
    } finally {
      setBusy(false);
      setRuns((n) => n + 1);
    }
  };
  const open = () => run(async () => {
    const r = await dualOpen();
    if (!r) return null;
    return r.kind === "task"
      ? t("{n} dokumen dari rekan siap disaring di bawah.", { n: formatInt(r.count) })
      : t("{n} keputusan rekan ditambahkan.", { n: formatInt(r.count) });
  });
  const send = (share: number | null) => run(async () => {
    const r = await dualSend(share);
    return r && t("{n} dokumen tersimpan di {file}. Kirim berkas ini kepada rekan Anda.", { n: formatInt(r.count), file: r.file });
  });
  const back = () => run(async () => {
    const r = await dualReturn();
    return r && t("{n} keputusan tersimpan di {file}. Kirim berkas ini kembali kepada rekan Anda.", { n: formatInt(r.count), file: r.file });
  });
  const second = s?.role === "second";
  const left = s ? s.differing - s.settled : 0;

  return (
    <section className="pnl">
      <div className="ph">{t("Skrining oleh dua peneliti")}<span className="ph-aside">{s ? progress(s) : ""}</span></div>
      <div className="ai-screen-body">
        <p className="muted ai-screen-note">
          {second
            ? t("Dokumen di proyek ini berasal dari rekan Anda. Saring semuanya tanpa membahas keputusan dengan rekan, lalu simpan hasilnya dan kirimkan kembali.")
            : t("Simpan berkas skrining dan kirimkan kepada rekan Anda. Rekan membukanya di proyek kosong pada Celah miliknya, menyaring tanpa melihat keputusan Anda, lalu mengirimkan hasilnya kembali. Berkas memuat data dokumen dan kriteria yang tersimpan, tanpa keputusan Anda.")}
        </p>
        <div className="topic-draft-bar">
          {second ? (
            <button type="button" className="btn btn-primary" disabled={off || !s.done} onClick={() => void back()}>{t("Simpan hasil untuk rekan")}</button>
          ) : s ? (
            <DualSend key={`${s.role}${s.total}`} state={s} disabled={off || empty} onSend={(share) => void send(share)} />
          ) : null}
          {second ? null : <button type="button" className="btn" disabled={off} onClick={() => void open()}>{t("Buka berkas dari rekan")}</button>}
        </div>
        {note ? <span className={note.error ? "refs-error" : "muted"} role={note.error ? "alert" : "status"}>{note.text}</span> : null}
        {error ? <span className="refs-error" role="alert">{error}</span> : null}
        {s?.agreement ? (
          <>
            <AgreementResult a={s.agreement} rows={[t("Anda: masuk"), t("Anda: keluar")]} cols={[t("Rekan: masuk"), t("Rekan: keluar")]} />
            <p className="muted ai-screen-note">
              {s.differing === 0 ? t("Tidak ada perbedaan keputusan.")
                : left === 0 ? t("Semua perbedaan sudah diselesaikan ({n} dokumen). Nilai kappa tetap dihitung dari keputusan awal.", { n: formatInt(s.differing) })
                  : t("{n} dari {total} perbedaan belum diselesaikan. Sebelum diselesaikan, analisis memakai keputusan Anda.", { n: formatInt(left), total: formatInt(s.differing) })}
            </p>
            <DualConflicts items={s.conflicts} busy={off} onResolve={(id, d) => void run(() => dualResolve(id, d).then(() => ""))} />
          </>
        ) : null}
      </div>
    </section>
  );
}
