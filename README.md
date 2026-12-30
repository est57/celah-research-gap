# Celah

Aplikasi desktop untuk analisis bibliometrik dan pencarian celah penelitian (*research gap*) yang didukung
bukti dokumen. Kumpulkan literatur dari OpenAlex, PubMed, Crossref, dan sumber lain, atau impor ekspor
Scopus, Web of Science, PubMed, dan RIS. Petakan bidangnya, lalu tinjau kandidat celah beserta dokumen
pendukungnya sampai menjadi draf bab yang siap disunting. Semua data tersimpan di komputer Anda.

*A desktop app for bibliometric analysis and evidence-backed research gap finding. The interface is
available in Indonesian and English (Settings > Display).*

![Gap Explorer: kandidat celah, bukti dokumen, skor, dan review](docs/screenshots/gap-explorer.png)

## Fitur

- **Kumpulkan dan rapikan data**: pencarian ke enam sumber terbuka (OpenAlex, Crossref, Semantic Scholar,
  PubMed, Europe PMC, arXiv) dan Scopus (dengan kunci API dan langganan institusi), impor file ekspor,
  penggabungan duplikat, sinonim kata kunci, penyatuan nama penulis dan institusi (dibantu ID Scopus),
  pelengkap rujukan dari Crossref dan Scopus, serta kuartil jurnal dari SJR dan CiteScore Scopus.
- **Analisis deskriptif**: produksi tahunan, sitasi, sumber (Bradford), penulis (Lotka), negara dan
  kolaborasi internasional, plot tiga bidang.
- **Struktur pengetahuan**: peta tematik, evolusi tema, analisis faktorial, jaringan ko-kemunculan,
  ko-sitasi, kopling bibliografis, historiograf, dan RPYS.
- **Pencarian celah**: tema peluang, Gap Explorer dengan skor dan bukti dokumen, Peta bukti yang
  menyilangkan dua aspek penelitian (misalnya metode dan lokasi), uji ide celah Anda sendiri, dan
  verifikasi ke literatur terbaru di luar koleksi.
- **Keluaran**: draf research gap dan draf metode & hasil (APA 7 atau IEEE, Indonesia atau English),
  ekspor BibTeX, RIS, CSV, dan gambar grafik.

| Alur kerja | Ringkasan |
| --- | --- |
| ![Alur kerja penelitian enam langkah](docs/screenshots/alur-kerja.png) | ![Ringkasan koleksi dan plot tiga bidang](docs/screenshots/ringkasan.png) |
| **Peta tematik** | **Negara & kolaborasi** |
| ![Peta tematik dengan empat kuadran](docs/screenshots/peta-tematik.png) | ![Peta dunia produksi dan kolaborasi](docs/screenshots/negara.png) |
| **Tema peluang** | **Draf research gap** |
| ![Tema yang tumbuh cepat tetapi jarang terhubung](docs/screenshots/tema-peluang.png) | ![Draf bab research gap dengan daftar pustaka](docs/screenshots/laporan.png) |

## Pemasangan

Unduh installer dari halaman [Releases](https://github.com/est57/celah-research-gap/releases/latest).
Setelah terpasang, Celah memperbarui dirinya sendiri lewat Pengaturan > Tentang > Periksa pembaruan.

| Sistem | Berkas |
| --- | --- |
| macOS Apple Silicon (M1 dan setelahnya) | `Celah_x.y.z_aarch64.dmg` |
| macOS Intel | `Celah_x.y.z_x64.dmg` |
| Windows 10/11 | `Celah_x.y.z_x64-setup.exe` (atau `.msi`) |
| Linux | `.AppImage`, `.deb`, atau `.rpm` |

Installer belum ditandatangani sertifikat pengembang berbayar, jadi sistem akan memberi peringatan sekali:

- **macOS**: buka `.dmg`, seret Celah ke Applications. Bila muncul "tidak dapat dibuka karena pengembang
  tidak dikenal", buka Pengaturan Sistem > Privasi & Keamanan, lalu klik **Tetap Buka**.
- **Windows**: bila SmartScreen muncul, klik **Info selengkapnya** lalu **Tetap jalankan**.
- **Linux (AppImage)**: jalankan `chmod +x Celah_*.AppImage`, lalu buka berkasnya.

Langkah pertama setelah dibuka: ikuti layar **Alur kerja**. Panduan lengkap bergambar ada di
[docs/PANDUAN.md](docs/PANDUAN.md).

## Pengembangan

```bash
npm ci
npm run tauri dev
```

| Perintah | Fungsi |
| --- | --- |
| `npm run dev` | Pratinjau browser dengan data contoh (tanpa backend) |
| `npm run tauri dev` | Aplikasi desktop lengkap |
| `npm run check` | Cek tipe TypeScript |
| `npm test` | Tes logika frontend (Vitest) |
| `npm run test:ui` | Tes tata letak semua halaman di lebar 1440, 1100, 800 (Playwright) |
| `cargo test --manifest-path src-tauri/Cargo.toml` | Tes backend |
| `cargo test --manifest-path src-tauri/Cargo.toml -- --ignored` | Tes dengan API sungguhan dan uji skala |
| `npm run tauri build` | Installer untuk sistem saat ini |
| `node scripts/gen-world.mjs` | Membuat ulang data peta dunia di `src/data/world.json` |
| `node scripts/screenshots.mjs` | Membuat ulang screenshot README (jalankan `npm run dev` lebih dulu) |
| `node scripts/guide-shots.mjs` | Membuat ulang gambar panduan di `docs/panduan/gambar` (jalankan `npm run dev` lebih dulu) |

Linux butuh `libwebkit2gtk-4.1-dev libappindicator3-dev librsvg2-dev patchelf libdbus-1-dev`.

## Lisensi

MIT. Lihat [LICENSE](LICENSE).
