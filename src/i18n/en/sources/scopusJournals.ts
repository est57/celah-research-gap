// English texts for Scopus journal metrics (Serial Title API) and Scopus author ids.
export const SCOPUS_JOURNALS: Record<string, string> = {
  "Metrik jurnal dari Scopus": "Journal metrics from Scopus",
  "belum diambil": "not fetched yet",
  "CiteScore, SNIP, SJR, dan bidang ilmu setiap jurnal diambil langsung dari Scopus berdasarkan ISSN. Bila jurnal tidak ditemukan di data SJR, kuartil diisi dari persentil CiteScore terbaik jurnal tersebut.":
    "CiteScore, SNIP, SJR and the subject areas of each journal are fetched directly from Scopus by ISSN. When a journal is not found in the SJR data, its quartile comes from the journal's best CiteScore percentile.",
  "Mengambil metrik...": "Fetching metrics...",
  "Ambil metrik {n} jurnal dari Scopus": "Fetch metrics for {n} journals from Scopus",
  "Semua jurnal ber-ISSN di koleksi sudah dicek ke Scopus.": "Every journal with an ISSN in the collection has been checked in Scopus.",
  "Sekitar 1 menit per 200 jurnal. Bisa dijalankan lagi untuk sisanya.": "About 1 minute per 200 journals. Run it again for the rest.",
  "{n} jurnal dicek, {gained} ditemukan di Scopus.": "{n} journals checked, {gained} found in Scopus.",
  "Pengambilan metrik dari Scopus hanya berjalan di aplikasi desktop.": "Fetching metrics from Scopus runs only in the desktop app.",
  "Memerlukan kunci API Elsevier di Pengaturan. Kuartil CiteScore dihitung Scopus dari sitasi empat tahun, sehingga dapat berbeda dari kuartil SJR. Kolom Dasar menunjukkan asal kuartil setiap sumber.":
    "Needs an Elsevier API key in Settings. Scopus computes the CiteScore quartile from four years of citations, so it can differ from the SJR quartile. The Basis column shows where each source's quartile comes from.",
  "Dasar": "Basis",
  "ID penulis Scopus sama": "same Scopus author id",
  "{n} afiliasi Scopus sama": "{n} shared Scopus affiliations",
  "ID penulis Scopus berbeda: Scopus mencatatnya sebagai profil terpisah, periksa dulu sebelum menyatukan.":
    "Different Scopus author ids: Scopus records them as separate profiles, so check before merging.",
  "Ejaan": "Spellings",
};
