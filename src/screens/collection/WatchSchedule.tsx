import { useState } from "react";
import { isDesktop } from "../../lib/api";
import { setWatchAuto } from "../../lib/apiWatch";
import { t, tk } from "../../i18n";

const OPTIONS: { days: 0 | 1 | 7; label: string }[] = [
  { days: 0, label: tk("Manual") },
  { days: 1, label: tk("Otomatis setiap hari") },
  { days: 7, label: tk("Otomatis setiap minggu") },
];

/** How often a watch runs by itself while Celah is open; new papers raise a notification. */
export function WatchSchedule({ id, days }: { id: number; days: 0 | 1 | 7 }) {
  const [value, setValue] = useState(days);
  const change = (next: 0 | 1 | 7) => {
    const before = value;
    setValue(next);
    if (isDesktop()) setWatchAuto(id, next).catch(() => setValue(before));
  };
  return (
    <label className="watch-schedule" title={t("Dijalankan otomatis selama Celah terbuka. Anda akan menerima notifikasi jika ada paper baru.")}>
      <span className="sr-only">{t("Jadwal pantauan")}</span>
      <select className="input" value={value} onChange={(e) => change(Number(e.target.value) as 0 | 1 | 7)}>
        {OPTIONS.map((o) => <option key={o.days} value={o.days}>{t(o.label)}</option>)}
      </select>
    </label>
  );
}
