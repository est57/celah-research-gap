import { useEffect, useState } from "react";
import { t } from "../../i18n";
import { call, isDesktop } from "../../lib/api";
import { saveIdea } from "../../lib/apiEntities";
import { formatInt, formatPct } from "../../lib/format";
import type { ThemeFit } from "../../lib/ownThemeTypes";
import { OwnThemeCard } from "./OwnThemeCard";

// The DEV check sits on the import itself so production builds drop the sample module entirely.
const sample = import.meta.env.DEV ? () => import("../../dev/sampleOwnThemes").then((m) => m.SAMPLE_OWN_THEMES) : null;

/** Themes from the researcher's own uploaded literature, compared with the collection. */
export function OwnThemes({ onSaved }: { onSaved?: () => void }) {
  const [themes, setThemes] = useState<ThemeFit[] | null>(null);
  const [note, setNote] = useState<{ text: string; error: boolean } | null>(null);
  const [busy, setBusy] = useState(false);
  const desktop = isDesktop();
  const load = () => {
    const get = desktop ? call<ThemeFit[]>("own_themes") : (sample?.() ?? Promise.resolve([]));
    get.then(setThemes).catch((e: unknown) => setNote({ text: e instanceof Error ? e.message : String(e), error: true }));
  };
  useEffect(load, [desktop]);

  const upload = async () => {
    if (!desktop) return setNote({ text: t("Pratinjau browser: pencarian hanya berjalan di aplikasi desktop."), error: true });
    setBusy(true);
    setNote(null);
    try {
      if ((await call<number | null>("import_own_theme")) !== null) load();
    } catch (e) {
      setNote({ text: e instanceof Error ? e.message : String(e), error: true });
    } finally {
      setBusy(false);
    }
  };
  const remove = async (id: number) => {
    if (desktop) await call<boolean>("delete_own_theme", { id }).catch(() => false);
    setThemes((all) => (all ?? []).filter((x) => x.id !== id));
  };
  const makeGap = async (a: string, b: string) => {
    try {
      if (desktop) await saveIdea(a, b);
      setNote({ text: t("\"{a}\" x \"{b}\" disimpan sebagai kandidat celah di Gap Explorer.", { a, b }), error: false });
      onSaved?.();
    } catch (e) {
      setNote({ text: e instanceof Error ? e.message : String(e), error: true });
    }
  };

  return (
    <section className="pnl own-themes">
      <div className="ph">
        {t("Tema mandiri")}
        <span className="ph-aside">{themes ? t("{n} tema", { n: formatInt(themes.length) }) : ""}</span>
      </div>
      <div className="own-body">
        <p className="muted own-intro">
          {t("Unggah file RIS, BibTeX, CSV, atau ekspor PubMed berisi literatur tema Anda, misalnya paper Anda sendiri atau artikel dari jurnal sasaran. File ini tidak ditambahkan ke koleksi. Celah hanya mengambil istilah utamanya untuk menunjukkan tema koleksi yang jarang bersinggungan dengan tema Anda.")}
        </p>
        <div className="about-actions">
          <button type="button" className="btn btn-primary" disabled={busy} onClick={() => void upload()}>{busy ? t("Membaca file...") : t("Unggah literatur tema")}</button>
          {note ? <span className={note.error ? "refs-error" : "muted"} role="status">{note.text}</span> : null}
        </div>
        {(themes ?? []).map((th) => (
          <OwnThemeCard key={th.id} theme={th} share={formatPct(th.collectionDocs, th.collectionTotal)}
            onGap={(b) => void makeGap(th.terms[0]?.term ?? th.name, b)} onRemove={() => void remove(th.id)} />
        ))}
      </div>
    </section>
  );
}
