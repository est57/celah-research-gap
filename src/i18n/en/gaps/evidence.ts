// Evidence map texts.
export const EVIDENCE: Record<string, string> = {
  "Peta bukti": "Evidence map",
  "Memuat peta bukti...": "Loading the evidence map...",
  "Membaca kategori dari judul dan abstrak...": "Reading categories from titles and abstracts...",
  "Peta ini menyilangkan dua aspek penelitian, misalnya metode dan lokasi, untuk menunjukkan gabungan yang jarang diteliti. Kategori dibaca dari judul dan abstrak sebagai draf, dan dapat Anda perbaiki.":
    "This map crosses two aspects of research, such as method and location, to show combinations that are rarely studied. Categories are read from titles and abstracts as a draft, which you can correct.",
  "{a} dan {b}": "{a} and {b}",

  // Aspects
  "Baris": "Rows",
  "Kolom": "Columns",
  "Ubah kategori": "Edit categories",
  "Ubah kategori {name}": "Edit categories of {name}",
  "Tambah aspek": "Add aspect",
  "Pilih templat aspek": "Choose an aspect template",
  "Sudah dipakai": "Already used",
  "Pakai templat": "Use template",
  "Aspek sendiri": "Your own aspect",
  "Untuk bidang yang memerlukan kategori khusus": "For fields that need special categories",
  "Tentukan nama, kategori, dan istilahnya": "Set its name, categories and terms",
  "Buat aspek": "Create aspect",
  "Tulis nama negara dalam bahasa Indonesia atau Inggris. Bila teks tidak menyebut negara, negara penulis dipakai sebagai perkiraan.":
    "Write country names in Indonesian or English. When the text names no country, the authors' country is used as an estimate.",
  "Pisahkan istilah dengan koma, dalam bahasa Indonesia dan Inggris bila perlu. Tanda * di akhir istilah mencakup semua akhirannya, misalnya survey* juga mengenali surveys.":
    "Separate terms with commas, in Indonesian and English where needed. A * at the end of a term covers every ending, for example survey* also finds surveys.",
  "Nama aspek": "Aspect name",
  "Kategori {n}": "Category {n}",
  "Nama negara": "Country name",
  "Nama kategori": "Category name",
  "Istilah kategori {n}": "Terms of category {n}",
  "Istilah, pisahkan dengan koma": "Terms, separated by commas",
  "Hapus kategori {n}": "Remove category {n}",
  "Tambah kategori": "Add category",
  "Hapus aspek": "Delete aspect",
  "Hapus aspek ini beserta {n} isian Anda?": "Delete this aspect and your {n} entries?",

  // Table
  "{n} dari {all} dokumen terbaca pada kedua aspek ({pct})": "{n} of {all} documents read on both aspects ({pct})",
  "{a}: {x} dokumen. {b}: {y} dokumen.": "{a}: {x} documents. {b}: {y} documents.",
  "Calon celah baru ditampilkan setelah sedikitnya {pct} dokumen terbaca. Lengkapi dokumen yang belum terbaca, atau tambahkan istilah pada kategorinya.":
    "Gap candidates are shown once at least {pct} of the documents are read. Complete the unread documents, or add terms to the categories.",
  "Lihat {n} dokumen yang belum terbaca": "View {n} unread documents",
  "Belum ada dokumen yang terbaca pada kedua aspek untuk: {names}.": "No documents read on both aspects yet for: {names}.",
  "Sembunyikan dari tabel": "Hide from the table",
  "Tampilkan dalam tabel": "Show in the table",
  "Terisi": "Covered",
  "Calon celah": "Gap candidate",
  "Jarang, cakupan belum cukup": "Rare, coverage too low",
  "Belum dapat dinilai": "Cannot be judged yet",
  "perkiraan {n}": "expected {n}",

  "Tidak relevan": "Not relevant",
  "tersimpan": "saved",
  "Batasi pada": "Limit to",
  "Semua dokumen": "All documents",
  "Simpan tabel sebagai CSV": "Save the table as CSV",
  "Calon celah: perkiraan sedikitnya 3 dokumen, jumlah dokumen paling banyak separuh perkiraan, peluang kebetulan paling besar 5% per sel (uji eksak Fisher satu arah), dan cakupan sedikitnya {pct}.":
    "Gap candidate: at least 3 documents expected, at most half of that found, a probability of chance of at most 5% per cell (one-sided Fisher exact test), and coverage of at least {pct}.",

  // Actions on a cell
  "Celah bukti": "Evidence gap",
  "Celah disimpan dan diperiksa untuk seluruh koleksi, tanpa batasan aspek ketiga.": "Gaps are saved and checked for the whole collection, without the limit of the third aspect.",
  "Buka di Gap Explorer": "Open in Gap Explorer",
  "Hapus dari Gap Explorer": "Remove from Gap Explorer",
  "Batalkan tanda tidak relevan": "Undo not relevant",
  "Simpan sebagai celah": "Save as gap",
  "Tandai tidak relevan": "Mark as not relevant",
  "Topik pencarian": "Search topic",
  "OpenAlex, 2 tahun terakhir. Tulis sebutan lain dengan pemisah koma, atau kosongkan untuk mencari di semua bidang.":
    "OpenAlex, last 2 years. Separate other names with commas, or leave empty to search every field.",
  "Anda menandai gabungan ini tidak relevan, sehingga tidak dihitung sebagai celah.": "You marked this combination as not relevant, so it is not counted as a gap.",

  // Completing with AI
  "Lengkapi dengan AI": "Complete with AI",
  "Menghitung biaya...": "Working out the cost...",
  "AI membaca judul dan abstrak dokumen yang belum terbaca, dan setiap kategori disertai kutipannya. Perkiraan biaya ditampilkan sebelum ada yang dikirim.":
    "AI reads the titles and abstracts of unread documents, and every category comes with its quote. The estimated cost is shown before anything is sent.",
  "Kirim abstrak ke AI": "Send abstracts to AI",
  "Kirim {n} judul dan abstrak ke {ai}?": "Send {n} titles and abstracts to {ai}?",
  "Sekitar {words} kata, beserta nama kategori dan istilah kedua aspek.": "About {words} words, plus the category names and terms of both aspects.",
  "Dokumen yang paling banyak disitasi dibaca lebih dulu. {n} dokumen lain menunggu giliran berikutnya.": "The most cited documents are read first. {n} other documents wait for the next run.",
  "{n} dokumen tanpa abstrak tidak dikirim.": "{n} documents without an abstract are not sent.",
  "Pemakaian ditagihkan pada kunci API Anda. AI dapat keliru, jadi periksa hasilnya melalui kutipan pada setiap dokumen.":
    "Usage is billed to your API key. AI can be wrong, so check the results against the quote on each document.",
  "AI sedang membaca {n} dokumen...": "AI is reading {n} documents...",
  "{n} dokumen dibaca AI. Pembacaan per aspek: {a} mendapat kategori, {b} di luar kategori yang ada, {c} tidak disebutkan.":
    "AI read {n} documents. Readings per aspect: {a} given a category, {b} outside the categories, {c} not stated.",
  "{n} pembacaan tidak dipakai karena kutipannya tidak ditemukan dalam teks. Dokumennya dapat Anda isi sendiri.":
    "{n} readings were not used because their quote was not found in the text. You can fill in those documents yourself.",
  "{n} dokumen lain masih dapat dibaca AI.": "{n} other documents can still be read by AI.",
  "Semua dokumen yang memiliki abstrak sudah dibaca. Sisanya dapat Anda isi sendiri.": "Every document with an abstract has been read. You can fill in the rest yourself.",
  "Periksa isian AI": "Check AI entries",
  "Dokumen yang dibaca AI": "Documents read by AI",
  "Cocokkan setiap kategori dengan kutipannya. Bila keliru, perbaiki melalui Periksa kategori; isian Anda selalu didahulukan.":
    "Compare each category with its quote. If it is wrong, correct it under Check categories; your own entries always go first.",
  "Hapus isian AI": "Remove AI entries",
  "Hapus semua isian AI pada aspek {a} dan {b}? Isian Anda sendiri tetap ada.": "Remove every AI entry on the aspects {a} and {b}? Your own entries stay.",
  "{n} dokumen yang terbaca pada kedua aspek memakai isian AI.": "{n} documents read on both aspects use AI entries.",
  "dibaca AI": "read by AI",
  "Di luar kategori yang ada": "Outside the categories",

  // Documents
  "Dokumen yang belum terbaca": "Unread documents",
  "Isi kategorinya agar dokumen ini ikut dihitung.": "Fill in the categories so these documents count.",
  "Gabungan ini lebih jarang daripada perkiraan. Periksa dahulu apakah gabungannya masuk akal untuk diteliti.":
    "This combination is rarer than expected. First check whether it makes sense to study.",
  "Gabungan ini tampak jarang, tetapi cakupan pembacaannya belum cukup untuk menyimpulkan.":
    "This combination looks rare, but too few documents are read to conclude that.",
  "Jumlah dokumennya belum cukup untuk dinilai. Dokumen yang sedikit di sini masih dapat terjadi secara kebetulan.":
    "There are too few documents to judge this. Finding few here may still be chance.",
  "Gabungan ini sudah cukup banyak dibahas dalam koleksi.": "The collection already covers this combination well enough.",
  "Belum ditemukan dokumen dalam koleksi ini.": "No documents found in this collection.",
  "diisi peneliti": "entered by the researcher",
  "draf dari judul dan abstrak": "draft from title and abstract",
  "perkiraan dari negara penulis": "estimated from the authors' country",
  "Tidak disebutkan": "Not stated",
  "Negara lain": "Another country",
  "Belum terbaca": "Not read",
  "Periksa kategori": "Check categories",
  "Simpan kategori": "Save categories",
  "Kembali ke draf": "Back to the draft",
};
