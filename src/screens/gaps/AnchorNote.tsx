import { formatPct } from "../../lib/format";
import { t } from "../../i18n";

/** Says which keywords dominate the collection and that gap combinations leave them out. */
export function AnchorNote({ anchors }: { anchors: [string, number][] }) {
  const list = anchors.map(([label, share]) => `${label} (${formatPct(Math.round(share * 1000), 1000)})`).join(", ");
  return (
    <div className="notice anchor-note">
      {t("Kata kunci berikut muncul di lebih dari separuh dokumen sehingga diperlakukan sebagai topik utama koleksi, bukan sebagai bagian dari celah: {list}. Celah kombinasi akan lebih beragam bila koleksi disusun dengan pencarian yang mencakup beberapa subtopik.", { list })}
    </div>
  );
}
