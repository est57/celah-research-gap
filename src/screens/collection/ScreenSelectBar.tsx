import { formatInt } from "../../lib/format";
import { REASON_LABEL, type Reason } from "../../lib/screeningTypes";
import { t } from "../../i18n";

interface Props {
  count: number;
  pageSize: number;
  reason: Reason;
  onAll: () => void;
  onClear: () => void;
  onDecide: (decision: "include" | "exclude") => void;
}

/** Ticks documents on this page and marks them all Include, or Exclude with the chosen reason. */
export function ScreenSelectBar({ count, pageSize, reason, onAll, onClear, onDecide }: Props) {
  const all = count === pageSize && count > 0;
  return (
    <div className="scr-select-bar" data-active={count > 0} role="region" aria-label={t("Dokumen terpilih")}>
      <label className="scr-select-all">
        <input type="checkbox" checked={all} ref={(el) => { if (el) el.indeterminate = count > 0 && !all; }} onChange={onAll} />
        <span>{count > 0 ? t("{n} dokumen dipilih", { n: formatInt(count) }) : t("Pilih semua di halaman ini ({n})", { n: formatInt(pageSize) })}</span>
      </label>
      {count > 0 ? (
        <>
          <button type="button" className="btn btn-primary" onClick={() => onDecide("include")}>{t("Masuk ({n})", { n: formatInt(count) })}</button>
          <button type="button" className="btn" onClick={() => onDecide("exclude")}>
            {t("Keluar: {reason} ({n})", { reason: t(REASON_LABEL[reason]).toLowerCase(), n: formatInt(count) })}
          </button>
          <button type="button" className="btn" onClick={onClear}>{t("Batalkan pilihan")}</button>
        </>
      ) : null}
    </div>
  );
}
