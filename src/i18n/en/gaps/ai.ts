// AI features (OpenAI, Google Gemini or DeepSeek): screening suggestions, semantic topics and the API key panel.
export const AI: Record<string, string> = {
  "{n} dokumen belum memiliki saran": "{n} documents without a suggestion",
  "Kriteria dan saran AI": "Criteria and AI suggestions",
  "Simpan kriteria": "Save criteria",
  "Kriteria tersimpan.": "Criteria saved.",
  "Kriteria belum disimpan.": "The criteria are not saved yet.",
  "Kriteria inklusi dan eksklusi": "Inclusion and exclusion criteria",
  "mis. Masuk: studi deteksi TB dari suara batuk atau citra. Keluar: kebijakan, tinjauan naratif, data genomik.":
    "e.g. Include: studies detecting TB from cough sounds or images. Exclude: policy, narrative reviews, genomic data.",
  "Meminta saran...": "Asking for suggestions...",
  "Minta saran untuk 50 dokumen berikutnya": "Get suggestions for the next 50 documents",
  "{n} saran baru ditambahkan. {left} dokumen belum memiliki saran.": "{n} new suggestions added. {left} documents still have none.",
  "Judul dan abstrak dikirim ke penyedia AI yang dipilih di Pengaturan, menggunakan kunci API Anda. Saran AI hanya bersifat membantu, dan keputusan Masuk atau Keluar tetap ditentukan oleh Anda. Saran sebelumnya dihapus jika kriteria diubah.":
    "Titles and abstracts are sent to the AI provider chosen in Settings, with your API key. AI suggestions only assist you, and you still decide Include or Exclude. Earlier suggestions are removed when the criteria change.",
  "Saran AI: {s}": "AI suggests: {s}",
  "Ragu": "Unsure",
  "Ikuti saran": "Follow suggestion",
  "AI: masuk": "AI: include",
  "AI: keluar": "AI: exclude",
  "Belum disaring, dengan saran AI ini": "Not screened yet, with this AI suggestion",
  "Ikuti saran AI untuk halaman ini ({n})": "Follow AI suggestions on this page ({n})",
  "Penyedia AI": "AI provider",
  "Pilih layanan yang digunakan untuk saran skrining, topik semantik, pemeriksaan mendalam, draf tinjauan, dan asisten riset. Judul dan abstrak hanya dikirim ke penyedia yang dipilih saat Anda menjalankan fitur AI, dan teks PDF hanya setelah Anda menyetujuinya. Vektor makna disimpan per model, sehingga perlu dibuat ulang setelah penyedia diganti.":
    "Choose the service used for screening suggestions, semantic topics, deep checks, review drafts and the research assistant. Titles and abstracts are sent to the chosen provider only when you run an AI feature, and the text of a PDF only after you agree. Meaning vectors are stored per model, so they need to be built again after the provider is changed.",
  "Kunci API Google Gemini (fitur AI)": "Google Gemini API key (AI features)",
  "Buat kunci di {link}. Biaya pemakaian ditagih oleh Google sesuai paket Gemini API Anda. Pada paket gratis, Google dapat memakai data yang dikirim untuk meningkatkan layanannya, sehingga untuk data yang bersifat rahasia sebaiknya gunakan paket berbayar.":
    "Create a key at {link}. Google bills usage according to your Gemini API plan. On the free tier Google may use the data sent to improve its services, so use a paid plan for confidential data.",
  "Kunci API DeepSeek (fitur AI)": "DeepSeek API key (AI features)",
  "Buat kunci di {link}. Biaya pemakaian ditagih oleh DeepSeek per permintaan. Data diproses di server DeepSeek di Tiongkok, sehingga periksa kebijakan institusi Anda sebelum mengirim data yang bersifat rahasia. DeepSeek tidak menyediakan vektor makna, sehingga topik semantik dan fitur turunannya tidak tersedia.":
    "Create a key at {link}. DeepSeek bills usage per request. Data is processed on DeepSeek servers in China, so check your institution's policy before sending confidential data. DeepSeek offers no meaning vectors, so semantic topics and the features built on them are unavailable.",
  "Topik semantik memerlukan vektor makna, sedangkan DeepSeek tidak menyediakannya. Pilih OpenAI atau Google Gemini di Pengaturan untuk memakai fitur ini.":
    "Semantic topics need meaning vectors, which DeepSeek does not offer. Choose OpenAI or Google Gemini in Settings to use this feature.",
  "Kunci API OpenAI (fitur AI)": "OpenAI API key (AI features)",
  "Digunakan untuk saran skrining, topik semantik, dan fitur AI lainnya. Buat kunci di {link}. Biaya pemakaian ditagih oleh OpenAI per permintaan dan terpisah dari langganan ChatGPT. Judul dan abstrak hanya dikirim ke OpenAI saat Anda menjalankan fitur AI, dan teks PDF hanya setelah Anda menyetujuinya.":
    "Used for screening suggestions, semantic topics and other AI features. Create a key at {link}. OpenAI bills usage per request, separately from a ChatGPT subscription. Titles and abstracts are sent to OpenAI only when you run an AI feature, and the text of a PDF only after you agree.",
  "Topik semantik": "Semantic topics",
  "Vektor makna dibuat untuk {n} dokumen.": "Meaning vectors created for {n} documents.",
  "Mengelompokkan dokumen...": "Grouping documents...",
  "Vektor makna belum tersedia. Klik Buat vektor makna untuk mengirim judul dan abstrak ke penyedia AI. Topik akan ditampilkan setelah proses selesai.":
    "No meaning vectors yet. Click Build meaning vectors to send titles and abstracts to the AI provider. Topics appear once this is done.",
  "{n} dokumen dikelompokkan menurut makna abstrak": "{n} documents grouped by abstract meaning",
  "{n} belum memiliki vektor": "{n} without a vector",
  "Jumlah topik": "Number of topics",
  "Mengirim ke penyedia AI...": "Sending to the AI provider...",
  "Buat vektor makna": "Build meaning vectors",
  "Menamai...": "Naming...",
  "Beri nama dengan AI": "Name with AI",
  "Pratinjau browser: topik di halaman ini adalah data contoh.": "Browser preview: the topics on this page are sample data.",
  "Sedang naik": "Rising",
  "{own} dokumennya terbit dalam 3 tahun terakhir (koleksi: {all})": "{own} of its documents appeared in the last 3 years (collection: {all})",
  "Daftar pustaka": "References",
  "Menyusun draf...": "Writing the draft...",
  "Susun ulang": "Write again",
  "Susun draf tinjauan pustaka": "Write a literature review draft",
  "Salin": "Copy",
  "Draf ini disusun AI hanya berdasarkan abstrak. Periksa setiap pernyataan dengan membaca dokumen aslinya sebelum digunakan.": "This draft was written by AI from abstracts only. Check every statement against the original documents before using it.",
  "Draf disimpan dan dapat diekspor sebagai Bab 2 di Laporan & ekspor.": "The draft is saved and can be exported as Chapter 2 in Report & export.",
  "{n} draf topik tersimpan": "{n} saved topic drafts",
  "Menyusun dokumen...": "Building the document...",
  "Ekspor Bab 2 (Word)": "Export Chapter 2 (Word)",
  "Dokumen Word ini berisi draf tinjauan pustaka per topik (disusun di Konseptual > Topik semantik), daftar pustaka gabungan, dan lampiran matriks literatur berorientasi lanskap dari sel yang diisi Anda atau AI. Untuk mengganti draf sebuah topik, susun ulang draf tersebut.":
    "The Word document holds the literature review draft per topic (written in Conceptual > Semantic topics), a combined reference list, and a landscape appendix with the literature matrix cells filled by you or AI. To replace a topic's draft, write it again.",
  "Belum ada draf. Buka Konseptual > Topik semantik, lalu klik Susun draf tinjauan pustaka pada topik yang relevan.":
    "No drafts yet. Open Conceptual > Semantic topics, then click Write a literature review draft on the relevant topics.",
  "{p} paragraf · {r} pustaka": "{p} paragraphs · {r} references",
  "Hapus draf ini?": "Delete this draft?",
  "Bab 2 (Word)": "Chapter 2 (Word)",
};
