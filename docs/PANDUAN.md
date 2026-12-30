# Panduan Celah

Celah adalah aplikasi desktop untuk memetakan sebuah bidang riset secara bibliometrik dan menemukan celah
penelitian yang didukung bukti dokumen. Semua data tersimpan di komputer Anda.

Gambar di panduan ini memakai data contoh. Nomor oranye pada gambar sesuai dengan nomor dalam kurung pada teksnya.
Tombol yang tampak pucat pada gambar akan aktif di aplikasi setelah koleksi atau kunci API tersedia.

## 1. Mulai cepat

Bila baru pertama kali memakai Celah, ikuti lima langkah berikut. Kunci API dan AI belum diperlukan.

1. [Kumpulkan dokumen](#3-mengumpulkan-dokumen): buka **Koleksi & impor**, tulis topik riset dalam bahasa Inggris, pilih sumber data,
   lalu klik **Cari**. Bila sudah memiliki ekspor Scopus, Web of Science, atau Zotero, klik **Impor file ekspor**.
2. [Rapikan data](#5-merapikan-data): buka **Alur kerja**. Kartu **Rapikan data** menunjukkan duplikat, sinonim, dan ejaan nama
   yang perlu diperiksa.
3. [Kenali bidangnya](#7-analisis): buka **Konseptual**. Peta tematik menunjukkan tema utama, tema yang baru muncul, dan
   tema yang jarang terhubung.
4. [Tinjau kandidat celah](#8-mencari-celah): buka **Gap Explorer**, baca bukti setiap kandidat, lalu tandai **Diterima**,
   **Perlu cek**, atau **Ditolak**. Periksa juga literatur terbaru.
5. [Susun laporan](#9-laporan): buka **Laporan & ekspor**. Celah yang Anda terima sudah tersusun menjadi draf yang dapat
   disimpan sebagai Word atau disalin.

Kandidat celah dan draf adalah titik awal. Periksa dokumen aslinya sebelum memakainya dalam tulisan.

## 2. Pemasangan dan pengaturan

### Memasang Celah

Unduh berkas yang sesuai dari halaman [Releases](https://github.com/est57/celah-research-gap/releases/latest).

| Sistem | Berkas |
| --- | --- |
| macOS Apple Silicon (M1 dan setelahnya) | `Celah_x.y.z_aarch64.dmg` |
| macOS Intel | `Celah_x.y.z_x64.dmg` |
| Windows 10/11 | `Celah_x.y.z_x64-setup.exe` |
| Linux | `.AppImage`, `.deb`, atau `.rpm` |

Buka berkasnya. Di macOS, seret Celah ke folder Applications. Sistem dapat memberi peringatan sekali karena
installer belum memakai sertifikat pengembang berbayar:

- **macOS**: buka Pengaturan Sistem > Privasi & Keamanan, lalu klik **Tetap Buka**.
- **Windows**: klik **Info selengkapnya**, lalu **Tetap jalankan**.
- **Linux (AppImage)**: jalankan `chmod +x Celah_*.AppImage`, lalu buka berkasnya.

### Mengenal layar utama

![Layar Alur kerja](panduan/gambar/01-alur-kerja.png)

1. **Menu proyek** untuk membuat atau mengganti proyek.
2. **Menu utama** di sisi kiri, disusun menurut urutan kerja: data, analisis, pencarian celah, lalu keluaran.
3. **Tombol pada kartu** membuka layar yang dibutuhkan untuk langkah tersebut.
4. **Tandai selesai** dan **Tambah catatan** untuk mencatat kemajuan Anda sendiri.

**Alur kerja** adalah tempat terbaik untuk memulai. Kartu dengan garis tepi biru adalah langkah berikutnya.
Kotak pencarian di bagian atas (Cmd K atau Ctrl K) mencari perintah, dokumen, dan penulis.

### Mengatur proyek

Gunakan satu proyek untuk satu topik. Setiap proyek memiliki koleksi, review, sinonim, dan ide masing-masing.

![Menu proyek](panduan/gambar/02-proyek.png)

1. Klik nama proyek (1).
2. Tulis nama proyek baru, lalu klik **Buat**. Untuk berpindah, klik **Buka** pada proyek yang dituju.
3. **Ekspor** menyimpan proyek sebagai satu file, dan **Impor proyek dari file** membukanya di komputer lain.

### Memasang kunci API

Kunci API bersifat opsional untuk pencarian dasar, tetapi membuat pencarian lebih lancar. Buka
**Pengaturan**, tab **Sumber data**.

| Layanan | Kegunaan | Tempat membuat kunci |
| --- | --- | --- |
| OpenAlex | Kuota pencarian milik sendiri | openalex.org/settings/api |
| Semantic Scholar | Mengurangi penolakan; cuplikan isi paper untuk uji mendalam | semanticscholar.org/product/api |
| NCBI (PubMed) | Pencarian besar lebih cepat | ncbi.nlm.nih.gov/account |
| Scopus (Elsevier) | Wajib untuk mencari di Scopus | dev.elsevier.com/apikey/manage |
| Unpaywall | Mencari PDF akses terbuka; cukup alamat email | tidak memerlukan kunci |

Crossref, Europe PMC, dan arXiv tidak memerlukan kunci.

### Memilih penyedia AI

Fitur AI bersifat opsional. Semua analisis bibliometrik dan Gap Explorer tetap berjalan tanpa AI.

![Pengaturan penyedia AI](panduan/gambar/03-pengaturan-kunci.png)

1. Pilih penyedia AI (1).
2. Buat kunci di situs penyedia tersebut, lalu tempel di kolom **Kunci API** (2).
3. Klik **Simpan** (3).

| Penyedia | Tempat membuat kunci | Yang perlu diketahui |
| --- | --- | --- |
| OpenAI | platform.openai.com/api-keys | Tagihan API terpisah dari langganan ChatGPT |
| Google Gemini | aistudio.google.com/apikey | Pada paket gratis, Google dapat memakai data yang dikirim untuk meningkatkan layanannya |
| DeepSeek | platform.deepseek.com/api_keys | Data diproses di Tiongkok; topik semantik dan fitur turunannya tidak tersedia |

Pemakaian ditagih oleh penyedia pada akun Anda. Kunci disimpan di keychain sistem, bukan di file. Judul dan
abstrak hanya dikirim ketika Anda menjalankan fitur AI, dan teks PDF hanya setelah Anda menyetujuinya.

### Mengubah tampilan dan bahasa

Buka **Pengaturan**, tab **Tampilan**, untuk mengganti bahasa (Indonesia atau English), tema, ukuran tampilan,
format angka, serta gaya sitasi dan bahasa bawaan laporan.

![Pengaturan tampilan](panduan/gambar/04-tampilan.png)

### Memperbarui aplikasi

Celah memberi tahu bila tersedia versi baru. Anda juga dapat membuka **Pengaturan**, tab **Tentang**, lalu klik
**Periksa pembaruan**. Koleksi tidak berubah, dan aplikasi dimulai ulang setelah pemasangan selesai.

## 3. Mengumpulkan dokumen

Koleksi yang memadai biasanya berisi ratusan sampai beberapa ribu dokumen.

### Mencari dari dalam Celah

![Form pencarian](panduan/gambar/05-cari-dokumen.png)

1. Tulis kata kunci (1). Gunakan bahasa Inggris, `OR` untuk sinonim, dan tanda kutip untuk frasa, misalnya
   `("deep learning" OR CNN) tuberculosis`.
2. Atur rentang tahun, jenis dokumen, dan jumlah maksimum per sumber (paling banyak 1.000), lalu centang
   sumbernya (2).
3. Klik **Cari** (3). Dokumen yang sudah ada dilewati atau digabungkan secara otomatis.

| Sumber | Kunci API | Catatan |
| --- | --- | --- |
| OpenAlex | disarankan | Paling lengkap: abstrak, kata kunci, afiliasi, rujukan berupa ID |
| Semantic Scholar | disarankan | Tanpa kunci sering ditolak karena kuota bersama |
| PubMed | opsional | Kunci menaikkan batas 3 menjadi 10 permintaan per detik |
| Crossref | tidak | Rujukan berupa teks, berguna untuk Akar sejarah dan Rujukan teratas |
| Europe PMC, arXiv | tidak | Biomedis dan pracetak |
| Scopus | wajib | Perlu langganan Scopus institusi; memuat ID penulis dan afiliasi Scopus |

### Mengimpor file ekspor

Klik **Impor file ekspor** (5 pada gambar di atas), lalu pilih filenya.

| Asal | Format |
| --- | --- |
| Scopus | `.csv`, `.bib`, atau `.ris`; centang kolom *References* saat mengekspor |
| Web of Science | `.txt` (*Plain text*, *Full record and cited references*) |
| PubMed | `.nbib` atau `.txt` (*PubMed format*) |
| Zotero, Mendeley, EndNote | `.ris` |

Mengimpor ulang file yang sama akan melengkapi dokumen yang sudah ada tanpa menggandakannya.

### Memakai Scopus

Pencarian Scopus memerlukan kunci API Elsevier dan langganan Scopus institusi. Langganan dikenali dari jaringan
kampus. Di luar kampus, isi *Token institusi Scopus* di Pengaturan; token diminta ke perpustakaan.

Elsevier membatasi pemakaian per minggu: 20.000 permintaan untuk pencarian dan metrik jurnal, serta 10.000 untuk
daftar rujukan. Bila kuota habis, Celah menampilkan perkiraan waktu kuota pulih.

### Memantau topik

Klik **Simpan sebagai pantauan** (4) agar pencarian dapat dijalankan lagi. Daftarnya ada di tab **Pantau topik**.

![Tab Pantau topik](panduan/gambar/06-pantau-topik.png)

- **Jalankan sekarang** menambahkan hanya terbitan yang belum ada di koleksi.
- Jadwal dapat diatur setiap hari atau setiap minggu. Jadwal berjalan selama Celah terbuka, dan Anda menerima
  notifikasi bila ada paper baru.

### Memeriksa kualitas metadata

Tab **Kualitas metadata** menunjukkan kelengkapan setiap bidang data dan analisis mana yang siap dipakai.

![Tab Kualitas metadata](panduan/gambar/07-kualitas.png)

| Yang kurang | Cara melengkapi |
| --- | --- |
| Daftar rujukan | *Lengkapi rujukan dari Crossref* di layar Intelektual (600 dokumen sekali jalan) |
| Rujukan dokumen Scopus | *Lengkapi rujukan dari Scopus* di layar yang sama (100 dokumen sekali jalan, memakai kuota mingguan) |
| Rujukan dan institusi | *Lengkapi rujukan & institusi dari OpenAlex* di **Intelektual**, tab Historiograf, atau **Penulis**, tab Afiliasi |

Daftar rujukan dibutuhkan oleh Ko-sitasi, Rujukan teratas, Kopling, Historiograf, dan Akar sejarah.

### Artikel yang ditarik

Celah memeriksa status penarikan artikel melalui Crossref, termasuk data Retraction Watch, setiap kali koleksi
bertambah dan mengulanginya setelah 30 hari. Dokumen bertanda **Ditarik** atau **Dipertanyakan** ditampilkan di
tab Kualitas metadata, daftar dokumen, bukti celah, dan draf laporan.

Celah tidak menghapus dokumen tersebut. Klik **Buka pemberitahuan**, baca alasannya, lalu putuskan apakah dokumen
masih layak dikutip. Dokumen tanpa DOI tidak dapat diperiksa.

## 4. PDF artikel

PDF membantu Celah menemukan keterbatasan dan saran penelitian yang ditulis penulis di badan artikel. PDF dibaca di
komputer Anda dan hanya kutipannya yang disimpan. Hasil pindaian tidak dapat dibaca karena tidak memuat teks.

### Melampirkan satu PDF

1. Di tab **Koleksi**, klik judul dokumen untuk membuka rinciannya.
2. Pada bagian **PDF artikel**, klik **Lampirkan PDF** dan pilih berkasnya.
3. Celah menampilkan kalimat tentang keterbatasan dan saran penelitian beserta halamannya. Nomor halaman mengikuti
   berkas PDF, sehingga dapat berbeda dari nomor yang tercetak.

![Bagian PDF artikel pada rincian dokumen](panduan/gambar/08-lampirkan-pdf.png)

Di rincian dokumen yang sama, Anda dapat menulis catatan dan tag, misalnya *bab 2* atau *sudah dibaca*.

### Melampirkan banyak PDF

Klik **Lampirkan banyak PDF** di tab Koleksi (paling banyak 300 berkas). Celah mencocokkan setiap berkas dengan
dokumen di koleksi melalui judul dan DOI.

![Hasil pencocokan banyak PDF](panduan/gambar/09-banyak-pdf.png)

| Status | Artinya | Yang perlu dilakukan |
| --- | --- | --- |
| Terlampir | Berkas pasti cocok | Tidak ada |
| Meragukan (2) | Ada beberapa kemungkinan dokumen | Pilih dokumennya (3), lalu klik **Lampirkan** (4) atau **Lewati** |
| Sudah ada | Dokumennya telah memiliki PDF | Pilih **Ganti PDF** atau **Lewati** |
| Tidak ditemukan | Tidak ada dokumen yang cocok | Lampirkan dari rincian dokumennya bila artikelnya ada di koleksi |
| Gagal | Berkas tidak memuat teks | Gunakan PDF asli, bukan hasil pindaian |

### Membaca PDF dengan AI

AI membaca teks lengkap artikel, lalu mengisi tujuan, metode, data, hasil, dan keterbatasan di
[Matriks literatur](#matriks-literatur). Fitur ini memerlukan
[kunci penyedia AI](#memilih-penyedia-ai).

1. Untuk satu artikel, klik **Baca dengan AI** di rincian dokumen. Untuk banyak artikel, centang artikelnya (5 pada
   gambar di atas), lalu klik **Baca ... PDF dengan AI** (1).
2. Periksa jumlah halaman dan kata (1) serta perkiraan biaya (2) pada kotak persetujuan.
3. Klik **Kirim dan baca** (3). Tidak ada teks yang dikirim sebelum Anda menekan tombol ini.

![Kotak persetujuan sebelum teks dikirim ke penyedia AI](panduan/gambar/10-persetujuan-ai.png)

Sebelum mengirim:

- Periksa lisensi artikelnya. Sebagian penerbit melarang pengiriman teks lengkap ke layanan AI.
- Jangan mengirim naskah yang bersifat rahasia.
- Tagihan sebenarnya dapat berbeda dari perkiraan; lihat akun penyedia AI Anda.

Setelah selesai:

- Setiap isian disertai kutipan asli dan halamannya. Jawaban yang kutipannya tidak ditemukan di PDF dibuang.
- Kutipan yang cocok belum menjamin isiannya tepat. Bandingkan keduanya, terutama bila Celah menandai angka yang
  tidak ada dalam kutipan.
- Isian yang Anda tulis tidak diubah. **Lepas** menghapus PDF beserta isian AI darinya, tetapi tidak menghapus isian
  Anda.

Tentang pembacaan banyak PDF:

- **Hentikan** menyelesaikan artikel yang sedang dibaca; sisanya tidak dikirim. Celah juga berhenti sendiri bila
  tiga artikel berturut-turut gagal. Hasil yang sudah selesai tetap tersimpan.
- Celah tidak menyimpan isi PDF. Untuk membaca PDF yang dilampirkan sebelumnya, pilih lagi berkasnya.
- Artikel yang pernah dibaca AI tidak dicentang agar tidak ditagih dua kali.

## 5. Merapikan data

Data yang belum rapi dapat memunculkan celah semu. Selesaikan bab ini sebelum membuka Gap Explorer.

### Menggabungkan duplikat

Duplikat yang persis sama sudah dilewati saat impor. Tab **Duplikat** di **Koleksi & impor** berisi pasangan yang
mirip, misalnya pracetak dan versi terbitnya.

![Tab Duplikat](panduan/gambar/11-duplikat.png)

1. Pilih rekaman yang dipertahankan (1). Celah menyarankan yang lebih lengkap.
2. Klik **Bukan duplikat** (2) bila keduanya memang berbeda, atau **Gabungkan** (3).

### Menyatukan sinonim kata kunci

Buka **Konseptual**, tab **Sinonim kata kunci**. Istilah seperti *CNN* dan *convolutional neural network* sebaiknya
dihitung sebagai satu istilah.

![Tab Sinonim kata kunci](panduan/gambar/12-sinonim.png)

1. Periksa isi setiap kelompok dan hapus centang pada istilah yang tidak termasuk.
2. Pilih istilah yang **dipakai**, lalu klik **Satukan**.
3. Untuk menambahkan sendiri, isi kolom **Satukan manual**.

Sinonim berlaku di semua analisis. Kata kunci asli pada dokumen tidak berubah.

### Menyatukan nama penulis

Buka **Penulis**, tab **Tabel penulis**.

![Penyatuan nama penulis](panduan/gambar/13-nama-penulis.png)

1. Bila banyak nama hanya berupa inisial, klik **Lengkapi nama dari OpenAlex** terlebih dahulu.
2. Baca bukti pada setiap kelompok: hijau berarti ada petunjuk bahwa orangnya sama, merah berarti perlu diperiksa.
3. Pilih nama utama, lalu klik **Satukan**. Gunakan **Pisahkan** bila keliru.

Nama dengan ID penulis Scopus yang sama diusulkan paling atas. ID tersebut berasal dari pencarian Scopus dan ekspor
CSV Scopus (kolom *Author(s) ID*).

### Membatasi dokumen yang dianalisis

Tab **Filter analisis** di **Koleksi & impor** membatasi analisis menurut tahun, jenis dokumen, sumber impor,
kuartil jurnal, atau sumber terbitan.

![Tab Filter analisis](panduan/gambar/16-filter.png)

Pilih kriterianya, periksa jumlah dokumen yang lolos di bagian bawah, lalu klik **Terapkan filter**. Filter berlaku
untuk semua analisis, Gap Explorer, verifikasi, dan laporan sampai Anda klik **Hapus filter**. Selama aktif, tanda
**Filter aktif** tampil di bagian atas layar.

## 6. Skrining

Skrining menentukan dokumen mana yang sesuai dengan kriteria penelitian. Langkah ini diperlukan untuk tinjauan
sistematis dan diagram PRISMA. Buka **Koleksi & impor**, tab **Skrining**.

### Menyaring dokumen

![Tab Skrining](panduan/gambar/14-skrining.png)

1. Tulis kriteria inklusi dan eksklusi (1), lalu klik **Simpan kriteria** (2).
2. Bila memakai AI, klik **Minta saran untuk 50 dokumen berikutnya** (3). Judul dan abstraknya dikirim ke penyedia AI.
3. Baca judul dan abstrak setiap dokumen. Klik **Masuk** (5) atau **Keluar** (6). Pilih **Alasan keluar** terlebih
   dahulu agar alasannya tercatat di diagram PRISMA.
4. **Ikuti saran** (4) menerapkan saran AI pada dokumen itu. Keputusan tetap ada pada Anda.

Dokumen yang *Keluar* tidak ikut dianalisis, sedangkan dokumen yang belum disaring tetap dianalisis. Mengubah kriteria
akan menghapus saran AI sebelumnya. Untuk mengukur keandalan saran AI, gunakan
[uji kesepakatan](#audit-dan-replikasi).

### Skrining oleh dua peneliti

Dua peneliti dapat menyaring dokumen yang sama secara terpisah dengan bertukar berkas, tanpa server atau akun.

![Skrining oleh dua peneliti](panduan/gambar/15-dua-peneliti.png)

1. **Anda**: simpan kriteria, lalu klik **Simpan berkas untuk rekan** (1). Pilih semua dokumen, atau 25% atau 10%
   secara acak. Kirimkan berkasnya. Berkas tidak memuat keputusan Anda.
2. **Rekan**: buat proyek kosong di Celah miliknya, buka berkas itu, saring semua dokumennya, klik **Simpan hasil
   untuk rekan**, lalu kirimkan kembali.
3. **Anda**: setelah menyaring dokumen yang sama, klik **Buka berkas dari rekan** (2).
4. Celah menampilkan Cohen's kappa (3) dan dokumen yang keputusannya berbeda. Diskusikan, lalu tetapkan **Keputusan
   akhir** (4) untuk setiap perbedaan.

Kappa dihitung dari keputusan awal kedua peneliti, sehingga tidak berubah setelah perbedaan diselesaikan. Nilainya
tercantum di Draf metode & hasil dan paket replikasi.

## 7. Analisis

| Pertanyaan | Layar |
| --- | --- |
| Seberapa besar dan seberapa cepat bidang ini tumbuh? | Ringkasan |
| Jurnal mana yang paling relevan dan ke mana naskah dapat dikirim? | Sumber |
| Siapa peneliti dan institusi utamanya? | Penulis |
| Negara mana yang aktif dan siapa bekerja sama dengan siapa? | Negara & kolaborasi, Sosial |
| Apa saja temanya dan bagaimana perkembangannya? | Konseptual |
| Karya mana yang menjadi landasan bidang ini? | Intelektual |

Hampir semua grafik dapat disimpan melalui tombol **SVG** atau **PNG** di kanan atas panelnya. Jaringan dan
historiograf dapat diperbesar dengan roda mouse dan digeser dengan menyeret.

### Ringkasan

![Layar Ringkasan](panduan/gambar/17-ringkasan.png)

Berisi informasi utama, produksi tahunan, sitasi per tahun, dan dokumen paling disitasi. Tahun berjalan digambar
berarsir karena datanya belum lengkap. **Plot tiga bidang** menghubungkan tiga hal sekaligus, misalnya penulis, kata
kunci, dan sumber; isi kolomnya dapat dipilih.

![Plot tiga bidang](panduan/gambar/18-tiga-bidang.png)

### Sumber

Berisi sumber paling relevan, hukum Bradford, serta tabel dan dinamika sumber.

**Kuartil jurnal**: unduh data dari scimagojr.com (*Download data*), lalu impor di tab Kuartil jurnal. Celah
mencocokkan jurnal lewat ISSN, lalu lewat judul, dan memakai kuartil terbaiknya. Dengan kunci API Elsevier, tab yang
sama juga mengambil CiteScore, SNIP, SJR, dan bidang ilmu dari Scopus (200 jurnal sekali jalan). Kuartil SJR
diutamakan; jurnal di luar data SJR mendapat kuartil dari persentil CiteScore terbaik (75 ke atas = Q1). Kolom
*Dasar* menunjukkan asal kuartil.

**Jurnal tujuan**: mengurutkan jurnal di koleksi yang banyak menerbitkan dokumen tentang celah yang sudah Anda terima.

![Tab Jurnal tujuan](panduan/gambar/19-jurnal-tujuan.png)

### Penulis

Berisi hukum Lotka, produksi dan dampak penulis, tabel penulis, serta afiliasi. Ejaan institusi digabung bila sama
setelah singkatan dibaca penuh (*Univ Malaya* = *University of Malaya*) atau bila memiliki ID afiliasi Scopus yang
sama. Kolom *Ejaan* menunjukkan jumlah ejaan yang digabung.

### Negara & kolaborasi

![Peta kolaborasi negara](panduan/gambar/20-negara.png)

SCP adalah publikasi satu negara, sedangkan MCP adalah publikasi beberapa negara. Klik titik pada jaringan untuk
menyorot kelompoknya. Bila peta kosong, lengkapi afiliasi di **Penulis**, tab Afiliasi.

### Konseptual

![Peta tematik](panduan/gambar/21-peta-tematik.png)

Klik sebuah tema untuk melihat rinciannya. Letak tema pada peta menunjukkan perannya:

| Kuadran | Artinya |
| --- | --- |
| Tema motor (kanan atas) | Berkembang dan penting bagi bidang ini |
| Tema dasar (kanan bawah) | Penting, tetapi masih umum |
| Tema niche (kiri atas) | Berkembang sendiri dan jarang terhubung dengan tema lain |
| Tema baru muncul atau menurun (kiri bawah) | Masih kecil; dapat menjadi peluang atau mulai ditinggalkan |

Tab lainnya berisi analisis kata, jaringan ko-kemunculan, evolusi tematik, dan analisis faktorial.

### Topik semantik

Mengelompokkan dokumen menurut makna abstrak, bukan kesamaan kata kunci. Fitur ini memerlukan kunci OpenAI atau
Google Gemini.

![Tab Topik semantik](panduan/gambar/22-topik-semantik.png)

1. Klik **Buat vektor makna** (1). Judul dan abstrak dikirim ke penyedia AI, lalu topiknya ditampilkan.
2. Bila perlu, klik **Beri nama dengan AI** (2).
3. **Susun draf tinjauan pustaka** (3) membuat draf untuk satu topik, yang kemudian tersedia di
   [Bab 2 (Word)](#bab-2-word).
4. **Cari kontradiksi antar-paper** (4) menampilkan pasangan temuan yang bertentangan.

Draf disusun hanya dari abstrak. Baca dokumen aslinya sebelum memakai suatu pernyataan.

### Intelektual

**Ko-sitasi** menunjukkan karya yang sering dirujuk bersama. Garis oranye putus-putus menandai dua kelompok yang
jarang terhubung.

![Jaringan ko-sitasi](panduan/gambar/23-ko-sitasi.png)

**Rujukan teratas** menandai karya yang sering dirujuk tetapi belum ada di koleksi. Klik **Tambahkan ke koleksi**
untuk karya yang memiliki DOI. Asalnya tercatat sebagai *OpenAlex (rujukan)*, sehingga dapat dihapus bersama bila
tidak jadi dipakai.

![Rujukan teratas](panduan/gambar/24-rujukan-teratas.png)

**Historiograf** menggambarkan alur sitasi antardokumen dari tahun ke tahun. Klik dokumen untuk melihat apa yang
disitasinya dan siapa yang menyitasinya.

![Historiograf](panduan/gambar/25-historiograf.png)

**Kopling bibliografis** mengelompokkan dokumen yang memiliki rujukan yang sama, dan **Akar sejarah** (RPYS)
menunjukkan tahun terbit karya lama yang paling banyak dirujuk.

## 8. Mencari celah

Urutan yang disarankan: lihat Tema peluang, tinjau kandidat di Gap Explorer, periksa [Peta bukti](#peta-bukti), uji
ide sendiri bila ada, lalu verifikasi celah yang diterima.

### Tema peluang

![Layar Tema peluang](panduan/gambar/26-tema-peluang.png)

Tema diambil dari kuadran niche dan baru muncul pada peta tematik, lalu diurutkan dari yang paling menjanjikan.
Dari setiap tema, Anda dapat membuka **Kandidat celah**, **Uji dengan ide lain**, atau **Lihat dokumen**.

Tab **Prediksi tren** memperkirakan kata kunci yang akan naik atau turun dalam dua tahun berikutnya, lengkap dengan
kisaran keyakinannya. Tanda *Data terbatas* berarti perkiraannya perlu dibaca dengan hati-hati.

![Tab Prediksi tren](panduan/gambar/27-prediksi-tren.png)

### Gap Explorer

![Gap Explorer](panduan/gambar/28-gap-explorer.png)

1. Pilih kandidat dari daftar (1). Gunakan menu di atasnya untuk menyaring jenis atau mengubah urutan.
2. Baca bukti dokumennya (2). *Saran penulis* menunjukkan apa yang disarankan sebuah artikel dan bukan bukti untuk
   celah tersebut.
3. Bila memakai AI, klik **Jalankan uji mendalam (AI)** (3).
4. Periksa skornya (4). *Kebaruan* menunjukkan seberapa jarang topik dibahas, *Bukti* menunjukkan banyaknya data
   pendukung, dan *Momentum* menunjukkan seberapa baru dokumennya.
5. Tentukan keputusan (5): **Diterima**, **Perlu cek**, atau **Ditolak**, dan tulis catatan bila perlu.
6. Klik **Verifikasi sekarang** atau **Cek ulang sekarang** (6) untuk memeriksa literatur terbaru.

Di bagian bawah rincian terdapat rumusan masalah, pertanyaan, dan tujuan penelitian sebagai titik awal, serta
**Calon kolaborator**. Rumuskan ulang sesuai konteks riset Anda. Semua keputusan tersimpan di tab **Riwayat review**.

### Jenis celah

| Jenis | Artinya |
| --- | --- |
| Kombinasi jarang | Dua kata kunci populer yang jarang muncul bersama |
| Baru muncul | Tema muda yang tumbuh cepat tetapi belum terhubung dengan tema lain |
| Niche | Tema matang yang terpisah dari tema utama |
| Struktural | Dua kelompok topik yang terhubung jauh lebih sedikit dari perkiraan |
| Front terisolasi | Kelompok dokumen yang banyak disitasi tetapi jarang berbagi rujukan dengan front utama |
| Eksplisit | Penulis sendiri menyebut hal yang belum diteliti (*future work*, keterbatasan) |
| Ide peneliti | Dua konsep yang Anda uji sendiri di **Uji ide celah** |
| Celah bukti | Gabungan dua aspek penelitian yang Anda simpan dari **Peta bukti** |

### Uji mendalam

AI memeriksa teks koleksi dan paper terbaru, lalu memberi putusan *Masih terbuka*, *Sebagian terjawab*, atau *Sudah
terjawab* beserta kutipan yang mendukung dan membantah. Kutipan yang tidak ditemukan di teks aslinya tidak
ditampilkan. Nilai **Kelayakan** membantu menilai apakah celah tersebut realistis untuk diteliti. Dengan kunci
Semantic Scholar, cuplikan isi paper ikut diperiksa.

### Peta bukti

Peta bukti menyilangkan dua aspek penelitian, misalnya metode dan objek, untuk menunjukkan gabungan yang jarang
diteliti. Setiap sel berisi jumlah dokumen pada gabungan itu. Fitur ini berlaku untuk semua bidang dan dapat dipakai
tanpa AI.

Buka **Gap Explorer**, tab **Peta bukti**, lalu pilih templat yang paling dekat dengan bidang Anda.

![Pilihan templat aspek](panduan/gambar/38-peta-templat.png)

- **Pakai templat** (1) menambahkan beberapa aspek beserta kategori dan istilahnya. Semuanya dapat diubah.
- **Buat aspek** (2) dipakai bila bidang Anda memerlukan kategori khusus, misalnya jenis naskah atau aliran teori.

Setelah itu, peta langsung ditampilkan.

![Tab Peta bukti](panduan/gambar/39-peta-bukti.png)

1. Pilih aspek untuk **Baris** (1) dan **Kolom**.
2. Bila perlu, gunakan **Batasi pada** (2) untuk melihat satu kategori dari aspek lain, misalnya hanya dokumen
   tentang Indonesia.
3. Periksa cakupannya (3), yaitu jumlah dokumen yang kategorinya diketahui pada kedua aspek. Calon celah baru
   ditampilkan bila cakupannya sedikitnya 60%.
4. Klik sel untuk melihat dokumennya. Mulai dari sel berbingkai oranye (4).
5. Arti warna sel tercantum di bawah tabel (5).
6. Simpan peta sebagai CSV, SVG, atau PNG (6) untuk naskah Anda.

| Tanda sel | Artinya |
| --- | --- |
| Terisi | Gabungan ini sudah cukup banyak dibahas dalam koleksi |
| Calon celah | Jauh lebih jarang daripada perkiraan, dan kecil kemungkinannya terjadi secara kebetulan |
| Jarang, cakupan belum cukup | Tampak jarang, tetapi terlalu banyak dokumen yang belum terbaca untuk menyimpulkannya |
| Belum dapat dinilai | Dokumennya terlalu sedikit; sel yang kosong pun masih dapat terjadi secara kebetulan |
| Tidak relevan | Anda menandai gabungan ini tidak masuk akal untuk diteliti |

*Perkiraan* adalah jumlah dokumen yang wajar bila kedua kategori tidak saling berkaitan.

### Menilai sel pada Peta bukti

![Isi sebuah sel pada Peta bukti](panduan/gambar/40-peta-sel.png)

1. Tanyakan dahulu apakah gabungannya masuk akal. Bila tidak, klik **Tandai tidak relevan** (2).
2. Baca dokumennya. Bila kategorinya keliru, klik **Periksa kategori** (4), perbaiki, lalu klik **Simpan kategori**.
   Isian Anda selalu didahulukan.
3. Isi **Topik pencarian**, lalu klik **Cek literatur terbaru** (3) untuk mencari paper dua tahun terakhir di
   OpenAlex.
4. Bila gabungannya masih menarik, klik **Simpan sebagai celah** (1). Celah itu muncul di Gap Explorer dan dapat
   direview serta dimasukkan ke laporan.

Sel yang jarang hanya berarti jarang *dalam koleksi Anda*. Penyebabnya bisa kata kunci pencarian yang sempit, jadi
periksa literaturnya sebelum menyebutnya celah.

### Menambah cakupan Peta bukti

Kategori dibaca dari judul dan abstrak dengan mencocokkan istilah. Bila cakupannya rendah, mulai dari istilahnya.

![Form Ubah kategori](panduan/gambar/41-peta-kategori.png)

1. Klik **Ubah kategori** di samping aspek, lalu sesuaikan nama kategorinya (1).
2. Tambahkan istilah (2) yang lazim di bidang Anda, dalam bahasa Indonesia dan Inggris. Tanda `*` mencakup semua
   akhiran, misalnya `survey*` juga mengenali *surveys*.
3. Klik **Tambah kategori** (3) bila ada yang belum tercakup. Satu aspek memuat paling banyak 12 kategori.
4. Klik **Simpan** (4). Peta dihitung ulang.

Untuk dokumen yang masih tersisa, klik **Lihat ... dokumen yang belum terbaca** dan isi sendiri, atau klik
**Lengkapi dengan AI**. Pilihan AI memerlukan [kunci penyedia AI](#memilih-penyedia-ai).

![Persetujuan sebelum abstrak dikirim ke penyedia AI](panduan/gambar/42-peta-ai.png)

1. Periksa jumlah dokumen dan penyedianya (1) serta perkiraan biayanya (2). Satu kali jalan mengirim paling banyak
   30 judul dan abstrak.
2. Klik **Kirim dan baca** (3). Tidak ada yang dikirim sebelum Anda menekan tombol ini.
3. Setelah selesai, klik **Periksa isian AI** dan bandingkan setiap kategori dengan kutipannya.

![Dokumen yang dibaca AI beserta kutipannya](panduan/gambar/43-peta-periksa-ai.png)

- Kutipan (1) selalu berasal dari judul atau abstrak. Jawaban yang kutipannya tidak ditemukan di sana tidak dipakai.
- Kutipan yang cocok belum menjamin kategorinya tepat. Perbaiki yang keliru melalui **Periksa kategori** (2).
- **Hapus isian AI** menghapus semua isian AI pada kedua aspek. Isian Anda sendiri tetap ada.
- Bila dipakai dalam naskah, sebutkan pemakaian AI ini. Kalimatnya tersedia di
  [Audit dan replikasi](#audit-dan-replikasi).

### Uji ide celah

![Tab Uji ide celah](panduan/gambar/29-uji-ide.png)

- **Dua konsep**: isi Konsep A (1) dan Konsep B, pisahkan sebutan lain dengan koma, lalu klik **Uji** (2). Klik
  **Simpan ke Gap Explorer** agar ide itu dapat direview dan dimasukkan ke laporan.
- **Tema mandiri**: klik **Unggah literatur tema** (3) dan pilih file literatur Anda. Celah menunjukkan kata kunci
  utama koleksi yang jarang bertemu tema itu. Klik **Jadikan kandidat celah** (4) pada yang menarik.

### Verifikasi

![Layar Verifikasi](panduan/gambar/30-verifikasi.png)

Klik **Verifikasi semua** untuk mencari paper dua tahun terakhir yang belum ada di koleksi. Paper bertanda *cocok*
memuat semua kata kunci celah. Tiga atau lebih paper cocok berarti celah itu mungkin sudah mulai dijawab, dan skornya
diturunkan. Baca paper yang cocok sebelum mengambil keputusan.

### Asisten riset

Asisten menjalankan analisis Celah untuk Anda dan merangkum hasilnya. Fitur ini memerlukan kunci penyedia AI.

![Layar Asisten riset](panduan/gambar/31-asisten.png)

1. Tulis pertanyaan, misalnya *Celah mana yang masih terbuka dan datasetnya tersedia?*
2. Ikuti langkah yang dijalankan. Langkah yang menambah dokumen atau mengganti saran skrining selalu menunggu
   persetujuan Anda.
3. Periksa kembali angka dan kutipannya di layar terkait.

## 9. Laporan

| Kebutuhan | Tab |
| --- | --- |
| Paragraf celah penelitian untuk pendahuluan | Draf research gap |
| Bagian metode dan hasil bibliometrik | Draf metode & hasil |
| Tabel perbandingan artikel | Matriks literatur |
| Tinjauan pustaka per topik | Bab 2 (Word) |
| Diagram alur seleksi | Diagram PRISMA |
| Pernyataan penggunaan AI dan lampiran data | Audit & replikasi |

### Draf research gap

![Draf research gap](panduan/gambar/32-draf-gap.png)

1. Pilih gaya sitasi APA 7 atau IEEE (1), bahasa, dan jumlah rujukan per celah.
2. Celah yang dimasukkan adalah yang Anda tandai *Diterima*. Ubah pilihannya melalui **Kelola di Gap Explorer** (2).
3. Simpan sebagai Word, Markdown, BibTeX, atau RIS (3), atau klik **Salin teks** (4).

Celah memberi peringatan bila draf mengutip dokumen yang sudah ditarik.

### Draf metode & hasil

Berisi paragraf data dan metode, kinerja publikasi, serta dokumen berpengaruh dan akar sejarah. Angkanya diambil dari
koleksi yang sedang dianalisis, termasuk filter dan sinonim yang aktif. Pilihan simpannya sama dengan draf di atas.
Periksa angka dan sesuaikan kalimatnya sebelum dipakai.

### Matriks literatur

![Matriks literatur](panduan/gambar/33-matriks.png)

1. **Isi dengan AI** (1) mengisi 30 dokumen berikutnya dari abstrak. Untuk hasil dari teks lengkap, gunakan
   [Baca dengan AI](#membaca-pdf-dengan-ai).
2. Klik sel (2) untuk menulis atau memperbaiki isinya.
3. **Ekspor CSV** (3) menyimpan matriks untuk dibuka di Excel.

| Tampilan sel | Asal isi |
| --- | --- |
| Huruf tebal | Anda; tidak akan ditimpa AI |
| Garis biru | AI, dari abstrak atau PDF; nomor halaman PDF ditampilkan bila ada |
| Warna pudar | Draf otomatis dari abstrak |

### Bab 2 (Word)

![Tab Bab 2](panduan/gambar/34-bab-2.png)

1. Susun draf untuk setiap topik di **Konseptual**, tab [Topik semantik](#topik-semantik).
2. Buka tab **Bab 2 (Word)**, periksa drafnya, dan hapus yang tidak diperlukan.
3. Klik **Ekspor Bab 2 (Word)**. Dokumennya memuat draf per topik, daftar pustaka gabungan, dan lampiran matriks.

### Diagram PRISMA

![Diagram PRISMA](panduan/gambar/35-prisma.png)

Angka diagram berasal dari catatan impor, skrining, dan filter. Selesaikan [skrining](#6-skrining) lebih dahulu
agar diagram mencerminkan proses seleksi yang lengkap. Simpan diagram sebagai SVG atau PNG, dan klik **Salin kalimat**
untuk teks bagian metode.

### Audit dan replikasi

Tab **Audit & replikasi** mencatat penggunaan AI pada proyek dan menyiapkan bukti yang dapat diperiksa orang lain.

![Tab Audit dan replikasi](panduan/gambar/36-audit.png)

1. **Paragraf metode penggunaan AI**: klik **Salin** (1). Paragraf ini menyebut model yang dipakai dan disusun dari
   data yang tercatat, bukan oleh AI.
2. **Uji kesepakatan peneliti dan AI**: pilih ukuran sampel, klik **Mulai uji kesepakatan** atau **Ambil sampel
   baru** (2), lalu nilai setiap dokumen tanpa melihat saran AI. Hasilnya dilaporkan sebagai Cohen's kappa dan tidak
   mengubah keputusan skrining Anda.
3. **Paket replikasi**: klik **Simpan paket replikasi** (3) untuk membuat satu file `.zip` berisi kueri, koleksi,
   keputusan skrining, kandidat celah, Peta bukti, matriks, jejak AI, dan angka PRISMA.

## 10. Cadangan dan bantuan

### Mengekspor dan mencadangkan

Buka **Koleksi & impor**, tab **Ekspor & cadangan**.

![Tab Ekspor dan cadangan](panduan/gambar/37-cadangan.png)

- **Ekspor koleksi**: pilih seluruh koleksi atau hasil filter, lalu simpan sebagai CSV, BibTeX, atau RIS.
- **Cadangkan sekarang**: menyimpan salinan lengkap proyek. Lakukan secara berkala dan simpan di luar laptop.
- **Pilih file cadangan**: memulihkan proyek dari cadangan. Isi proyek saat ini diganti seluruhnya, tetapi
  salinannya disimpan otomatis lebih dahulu di folder *cadangan-otomatis*.

File cadangan dan ekspor proyek tidak dienkripsi agar dapat dibuka di komputer lain. Simpan di tempat yang aman.
Jangan menyalin berkas basis data secara langsung ketika Celah sedang terbuka.

### Privasi

- **Penyimpanan**: basis data dienkripsi (SQLCipher) dengan kunci acak di keychain sistem. Bila keychain hilang,
  misalnya setelah instal ulang sistem, data hanya dapat dipulihkan dari cadangan.
- **Jaringan**: Celah hanya menghubungi layanan riset yang Anda pakai, penyedia AI yang Anda pilih, dan GitHub untuk
  pembaruan, semuanya melalui HTTPS. Tidak ada telemetri.
- **AI**: judul dan abstrak hanya dikirim ketika Anda menjalankan fitur AI. Teks PDF hanya dikirim setelah Anda
  menyetujuinya.

### Pintasan

| Tombol | Fungsi |
| --- | --- |
| Cmd K / Ctrl K | Cari perintah, dokumen, atau penulis |
| Tab, Enter, Spasi | Pindah dan memilih, termasuk dokumen di historiograf |
| Roda mouse, seret | Memperbesar dan menggeser jaringan dan historiograf |

### Masalah umum

| Gejala | Penyelesaian |
| --- | --- |
| Pencarian OpenAlex atau Semantic Scholar ditolak | Kuota bersama habis; [pasang kunci API sendiri](#memasang-kunci-api) |
| Scopus menolak pencarian, rujukan, atau metrik jurnal | Gunakan jaringan kampus atau isi token institusi di Pengaturan |
| Kuota Scopus habis | Tunggu sampai waktu yang ditampilkan |
| Ko-sitasi, Akar sejarah, atau Rujukan teratas kosong | [Lengkapi rujukan](#memeriksa-kualitas-metadata) atau impor ekspor Scopus/WoS yang memuat rujukan |
| Historiograf atau kopling kosong | Lengkapi rujukan dari OpenAlex di **Intelektual**, tab Historiograf |
| Peta negara kosong | Lengkapi afiliasi di **Penulis**, tab Afiliasi |
| Kandidat celah tampak tidak masuk akal | [Satukan sinonim dan nama penulis](#5-merapikan-data), lalu tinjau lagi |
| Peta bukti tidak menampilkan calon celah | [Tambah cakupannya](#menambah-cakupan-peta-bukti) sampai sedikitnya 60%; bila sudah, memang belum ada gabungan yang cukup jarang |
| Jumlah dokumen pada analisis lebih sedikit dari koleksi | Periksa Filter analisis dan dokumen yang ditandai *Keluar* |
| Fitur AI ditolak atau tombolnya tidak dapat diklik | [Pasang kunci penyedia AI](#memilih-penyedia-ai) |
| Topik semantik tidak tersedia | DeepSeek tidak mendukungnya; pilih OpenAI atau Google Gemini |
| PDF gagal dibaca | Berkas kemungkinan hasil pindaian; gunakan PDF asli dari penerbit |

Bila masalah berlanjut, buka **Pengaturan**, tab **Tentang**, klik **Salin info untuk laporan masalah**, lalu
sertakan dalam laporan di [GitHub](https://github.com/est57/celah-research-gap/issues).
