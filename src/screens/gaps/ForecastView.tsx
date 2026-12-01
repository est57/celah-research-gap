import { useEffect, useState } from "react";
import { ScreenMessage } from "../../components/ScreenMessage";
import { isDesktop } from "../../lib/api";
import { topicForecast, type Forecast } from "../../lib/apiDeep";
import { formatInt } from "../../lib/format";
import { t } from "../../i18n";
import { ForecastCard } from "./ForecastCard";

const sample = import.meta.env.DEV ? () => import("../../dev/sampleForecast").then((m) => m.SAMPLE_FORECAST) : null;

/** Keywords whose share of the collection is projected to rise or fall in the next two years. */
export function ForecastView({ version }: { version: number }) {
  const [data, setData] = useState<Forecast | null>(null);
  const [error, setError] = useState<string | null>(null);
  const desktop = isDesktop();
  useEffect(() => {
    (desktop ? topicForecast() : (sample?.() ?? Promise.resolve(null))).then(setData).catch((e: unknown) => setError(e instanceof Error ? e.message : String(e)));
  }, [desktop, version]);

  if (error) return <ScreenMessage><span role="alert">{error}</span></ScreenMessage>;
  if (!data) return <ScreenMessage>{t("Menghitung tren...")}</ScreenMessage>;
  if (data.keywords.length === 0) return <ScreenMessage>{t("Prediksi tren memerlukan minimal 4 tahun terbit dengan jumlah dokumen yang memadai.")}</ScreenMessage>;
  return (
    <div className="sem-screen">
      {!desktop ? <div className="notice">{t("Pratinjau browser: angka di halaman ini adalah data contoh.")}</div> : null}
      <p className="muted matrix-intro">
        {t("Grafik menunjukkan persentase paper setiap tahun ({from}-{to}, {n} paper) yang memuat kata kunci tersebut, beserta perkiraan untuk dua tahun berikutnya dengan kisaran keyakinan 90%. Perhitungan memakai persentase, bukan jumlah paper, agar hasilnya tidak dipengaruhi besar kecilnya hasil pencarian. Sinyal dini menandai kata kunci yang paper terbarunya disitasi jauh lebih cepat dari rata-rata koleksi.", {
          from: data.from, to: data.to, n: formatInt(data.totals.reduce((a, b) => a + b, 0)),
        })}
      </p>
      <div className="sem-list">
        {data.keywords.map((k) => <ForecastCard key={k.label} item={k} />)}
      </div>
    </div>
  );
}
