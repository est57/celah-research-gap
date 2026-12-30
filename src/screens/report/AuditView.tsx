import { useEffect, useState } from "react";
import { isDesktop } from "../../lib/api";
import { aiAudit, exportReplication, type AiUsage } from "../../lib/apiAudit";
import { formatInt } from "../../lib/format";
import { t } from "../../i18n";
import { AgreementPanel } from "./AgreementPanel";

const sample = import.meta.env.DEV ? () => import("../../dev/sampleAudit").then((m) => ({ usage: m.SAMPLE_USAGE, methods: m.SAMPLE_METHODS })) : null;

/** How AI was used, a methods paragraph about it, the agreement check and the replication package. */
export function AuditView() {
  const [data, setData] = useState<{ usage: AiUsage; methods: string } | null>(null);
  const [note, setNote] = useState<string | null>(null);
  const desktop = isDesktop();
  const load = () => {
    (desktop ? aiAudit() : (sample?.() ?? Promise.resolve(null))).then(setData).catch(() => undefined);
  };
  useEffect(load, [desktop]);

  const copy = async () => {
    try { await navigator.clipboard.writeText(data?.methods ?? ""); setNote(t("Tersalin")); } catch { setNote(t("Gagal menyalin; pilih teks lalu salin manual.")); }
  };
  const save = async () => {
    setNote(null);
    try {
      const file = await exportReplication();
      if (file) setNote(t("Tersimpan sebagai {name}", { name: file }));
    } catch (e) {
      setNote(e instanceof Error ? e.message : String(e));
    }
  };
  const u = data?.usage;
  const rows: [string, string][] = u ? [
    [t("Saran skrining AI"), t("{n} dokumen ({i} masuk, {e} keluar, {r} ragu)", { n: formatInt(u.suggestions), i: formatInt(u.suggestInclude), e: formatInt(u.suggestExclude), r: formatInt(u.suggestUnsure) })],
    [t("Saran yang sesuai keputusan peneliti"), t("{f} dari {d}", { f: formatInt(u.followed), d: formatInt(u.decided) })],
    [t("Sel matriks literatur"), t("{a} diisi AI dari abstrak, {p} diisi AI dari PDF, {u} diisi peneliti", { a: formatInt(u.matrixAiCells - u.matrixPdfCells), p: formatInt(u.matrixPdfCells), u: formatInt(u.matrixUserCells) })],
    [t("Artikel yang dibaca AI dari PDF"), formatInt(u.pdfReads)],
    [t("Pembacaan AI untuk Peta bukti"), t("{n} pembacaan per aspek, {r} tidak dipakai karena tanpa kutipan yang cocok", { n: formatInt(u.evidenceReads), r: formatInt(u.evidenceRejected) })],
    [t("Vektor makna"), formatInt(u.vectors)],
    [t("Draf tinjauan, uji mendalam, kontradiksi"), `${formatInt(u.drafts)} · ${formatInt(u.deepChecks)} · ${formatInt(u.conflicts)}`],
    [t("Asisten riset"), t("{r} percakapan, {s} langkah, {a} disetujui, {d} ditolak", { r: formatInt(u.agentRuns), s: formatInt(u.agentSteps), a: formatInt(u.agentApproved), d: formatInt(u.agentDeclined) })],
    [t("Model"), [...u.usedModels, ...(u.modelsUnrecorded ? [t("sebagian hasil lama tidak mencatat nama modelnya")] : [])].join("; ") || "-"],
  ] : [];

  return (
    <div className="matrix-screen">
      {!desktop ? <div className="notice">{t("Pratinjau browser: angka di halaman ini adalah data contoh.")}</div> : null}
      <section className="pnl">
        <div className="ph">{t("Jejak penggunaan AI")}<span className="ph-aside">{u?.firstUse ? `${u.firstUse} - ${u.lastUse}` : ""}</span></div>
        <dl className="audit-list">{rows.map(([k, v]) => <div key={k}><dt>{k}</dt><dd>{v}</dd></div>)}</dl>
        <div className="ai-screen-body">
          <strong>{t("Paragraf metode penggunaan AI")}</strong>
          <p className="audit-methods">{data?.methods || t("Belum ada fitur AI yang digunakan pada proyek ini.")}</p>
          <div className="topic-draft-bar">
            <button type="button" className="btn" disabled={!data?.methods} onClick={() => void copy()}>{t("Salin")}</button>
            <span className="muted">{t("Paragraf disusun dari data yang tercatat, bukan oleh AI.")}</span>
          </div>
        </div>
      </section>
      <AgreementPanel onChange={load} />
      <section className="pnl">
        <div className="ph">{t("Paket replikasi")}</div>
        <div className="ai-screen-body">
          <p className="muted ai-screen-note">{t("Satu file .zip berisi kueri pencarian, catatan impor, koleksi, keputusan skrining beserta saran AI, sampel uji kesepakatan, hasil skrining dua peneliti, dokumen yang dianalisis, kandidat celah dan review, hasil uji mendalam, matriks literatur, jejak AI, dan angka PRISMA. Lampirkan pada naskah atau bagikan kepada penelaah agar proses Anda dapat diperiksa dan diulang.")}</p>
          <div className="topic-draft-bar">
            <button type="button" className="btn btn-primary" disabled={!desktop} onClick={() => void save()}>{t("Simpan paket replikasi")}</button>
            {note ? <span className="muted" role="status">{note}</span> : null}
          </div>
        </div>
      </section>
    </div>
  );
}
