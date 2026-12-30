// English texts for the gaps area, keyed by the Indonesian source text.
import { MATRIX } from "./matrix";
import { AI } from "./ai";
import { EVIDENCE } from "./evidence";
import { DEEP } from "./deep";
import { AGENT } from "./agent";
import { AUDIT } from "./audit";
import { IDEAS } from "./ideas";
import { LABELS } from "./labels";
import { PRISMA } from "./prisma";
import { OWN_THEMES } from "./ownThemes";

const EXPLORER: Record<string, string> = {
  "Kandidat celah": "Gap candidates",
  "Riwayat review": "Review history",
  "Pencarian celah": "Gap finding",
  "Mencari kandidat celah dari semua analisis...": "Finding gap candidates across all analyses...",
  "Belum ada kandidat celah": "No gap candidates yet",
  "Diperlukan lebih banyak dokumen yang memiliki kata kunci. Tambahkan dokumen dari OpenAlex atau PubMed, atau impor ekspor Scopus/WoS.":
    "More documents with keywords are needed. Add documents from OpenAlex or PubMed, or import a Scopus/WoS export.",
  "Pratinjau browser: kandidat di halaman ini adalah data contoh.": "Browser preview: the candidates on this page are sample data.",

  // Gap list
  "Daftar kandidat celah": "Gap candidate list",
  "Jenis celah": "Gap type",
  "Semua jenis ({n})": "All types ({n})",
  "Urutan": "Sort order",
  "Skor tertinggi": "Highest score",
  "Belum direview dulu": "Unreviewed first",
  "Tidak ada kandidat untuk filter ini.": "No candidates for this filter.",
  "{shown} dari {all} ditampilkan · {accepted} diterima · {rejected} ditolak":
    "{shown} of {all} shown · {accepted} accepted · {rejected} rejected",

  // Gap detail
  "Kepercayaan": "Confidence",
  "Dibangun dari sinyal analisis": "Built from analysis signals",
  "Buka": "Open",
  "Bukti dari dokumen": "Evidence from documents",
  "{n} sitasi": "{n} citations",
  "Verifikasi terhadap literatur terbaru": "Verification against recent literature",

  // Check result
  "{m} dari {n} paper baru memuat semua kata kunci · dicek {time}": "{m} of {n} new papers contain all keywords · checked {time}",
  "Kueri:": "Query:",
  "cocok": "match",
  "terkait": "related",
  "Tidak ada paper baru di luar koleksi untuk kueri ini.": "No new papers outside the collection for this query.",

  // Review panel
  "Skor dan review": "Score and review",
  "Skor celah": "Gap score",
  "Kebaruan menunjukkan seberapa jarang gabungan ini dibahas, Bukti menunjukkan banyaknya data pendukung, dan Cakupan menunjukkan berapa banyak dokumen yang terbaca pada kedua aspek.":
    "Novelty shows how rarely this combination is studied, Evidence how much supporting data there is, and Coverage how many documents are read on both aspects.",
  "Kebaruan menunjukkan seberapa jarang topik dibahas, Bukti menunjukkan banyaknya data pendukung, dan Momentum menunjukkan seberapa baru dokumennya dibandingkan koleksi.":
    "Novelty shows how rarely the topic is studied, Evidence how much supporting data there is, and Momentum how recent its documents are compared with the collection.",
  "Review": "Review",
  "Status review": "Review status",
  "Catatan": "Note",
  "mis. cek ketersediaan dataset lokal": "e.g. check whether a local dataset is available",
  "Simpan catatan": "Save note",
  "Verifikasi": "Verification",
  "Cari paper 2 tahun terakhir di luar koleksi yang mungkin sudah menjawab celah ini.":
    "Search for papers from the last 2 years outside the collection that may already answer this gap.",
  "Memverifikasi...": "Verifying...",
  "Cek ulang sekarang": "Check again now",
  "Verifikasi sekarang": "Verify now",

  // Review history
  "Memuat riwayat review...": "Loading review history...",
  "Belum ada review": "No reviews yet",
  "Tandai celah sebagai Diterima, Perlu cek, atau Ditolak di Gap Explorer; keputusannya tersimpan di sini.":
    "Mark gaps as Accepted, Needs check, or Rejected in Gap Explorer; your decisions are kept here.",
  "Tidak ada review dengan status ini.": "No reviews with this status.",
  "Pratinjau browser: review di halaman ini adalah data contoh.": "Browser preview: the reviews on this page are sample data.",
  "Saring menurut status": "Filter by status",
  "Semua": "All",
  "{n} celah tidak muncul di analisis saat ini karena filter atau koleksi berubah; keputusannya tetap tersimpan.":
    "{n} gaps do not appear in the current analysis because the filter or collection changed; their decisions are still kept.",
  "diperbarui {date}": "updated {date}",
  "skor {n}": "score {n}",
  "Belum diverifikasi": "Not verified yet",
  "Tidak muncul di analisis saat ini": "Not in the current analysis",
  "Batal": "Cancel",
  "Hapus": "Remove",
  "Celah ini tidak muncul dengan filter dan koleksi saat ini": "This gap does not appear with the current filter and collection",
  "Buka di Explorer": "Open in Explorer",
  "Hapus review": "Delete review",
  "bobot {w}%, kontribusi {c}": "weight {w}%, contribution {c}",
  "faktor pengali skor": "score multiplier",
  "Kontribusi terbesar skor berasal dari {part}.": "The largest share of the score comes from {part}.",
};

export const DICT: Record<string, string> = { ...EXPLORER, ...IDEAS, ...LABELS, ...PRISMA, ...OWN_THEMES, ...MATRIX, ...AI, ...DEEP, ...AGENT, ...AUDIT, ...EVIDENCE };
