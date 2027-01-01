# Irsyads Curriculum

Sumber baru `curriculum.irsyads.com` dengan Rust, Leptos, dan WebAssembly. Modul ini dipasang di jalur `/kurikulum/`.

**Status publik** — Kalender dan buku SOP berstatus usulan. Rilis yang berjalan dikelola pemilik. Kode Worker, basis data dan akun dalam cabang ini disiapkan untuk ditinjau melalui PR. Pemasangan dilakukan terpisah.

- Mulai di [beranda](https://curriculum.irsyads.com/kurikulum/). Cari SOP berdasarkan kejadian, judul, kode, atau formulir. Hasil dari indeks publik membuka langkah, pelaksana, waktu, dan tabel yang tersedia. Lampiran internal R36a ditandai terpisah.
- Jalur tambahan mencakup `/kurikulum/pustaka/`, `/kurikulum/paparan/`, `/kurikulum/tim/`, dan `/kurikulum/wakakur/`. Profil dan potret diterbitkan pengelola dari penyimpanan terpisah. Tanpa bahan itu, portal menampilkan jabatan dan lambang madrasah.
- Baca [panduan Cloudflare](docs/CLOUDFLARE.md) untuk contoh Wrangler, skema SQLite dan nama secret. [Panduan ruang tim](docs/RUANG_TIM.md) menjelaskan peran, proses persetujuan dan server lokal. [Pustaka privat](docs/PUSTAKA_PRIVAT.md) menjelaskan pembacaan buku lewat Google Drive.
- Seluruh logika aplikasi ditulis dalam Rust. Trunk dan worker-build menghasilkan pemuat WebAssembly. Logo pena dan maskot berasal dari aset situs Irsyads, lambang ICN dari materi madrasah.

Mulai dari [AGENTS.md](AGENTS.md) untuk aturan kerja dan [docs/PETA_SITUS_TAYANG.md](docs/PETA_SITUS_TAYANG.md) untuk halaman yang perlu dibangun ulang.

## Susunan

| Berkas | Isi |
| --- | --- |
| `content/kalender.json` | Kalender akademik |
| `content/sop.json` | Daftar isi buku SOP |
| `content/sop/<kode>.json` | Isi satu SOP atau ketentuan |
| `src/data.rs` | Bentuk data dan tes isinya |
| `src/muat.rs` | Mengambil isi terbaru dari GitHub |
| `src/sunting.rs` | Halaman sunting |
| `src/kalender/`, `kalender.css` | Kalender bulanan, detail tanggal, PDF dan iCalendar |
| `src/halaman.rs` | Tampilan setiap halaman |
| `src/lib.rs` | Alamat halaman, kepala, dan kaki situs |
| `src/tema.rs` | Tema terang dan gelap |
| `src/bin/kemas.rs` | Pengemas hasil build |
| `edge/` | Worker Cloudflare Rust, konfigurasi contoh, skema SQLite |
| `server/` | Layanan lokal Axum dan SQLite |
| `shared/` | Hak akses, validasi dan perubahan status yang digunakan kedua server |
| `src/cari.rs`, `src/istilah.json` | Pencarian dan istilah bantu berdasarkan R36a |
| `src/tim.rs`, `src/presentasi.rs`, `src/profil.rs` | Ruang tim, paparan dan profil Wakakur |
| `src/ajuan.rs` | Ajuan, laporan dan catatan mengajar; lihat [panduannya](docs/AJUAN.md) |
| `src/ttd.rs`, `shared/cap.rs` | Tanda tangan PDF; lihat [rancangannya](docs/TANDA_TANGAN.md) |
| `identitas.css`, `assets/seni/` | Identitas visual, ilustrasi dan animasi |
| `style.css` | Gaya; warna dan huruf dasarnya dari `assets/tokens.css` |

## Mengubah isi

Cara termudah: buka <https://curriculum.irsyads.com/kurikulum/sunting/>, ubah isinya dan pilih **Salin isi berkas**. Tempel hasilnya ke berkas yang sesuai di cabang baru, periksa perubahannya dan ajukan PR. Jangan langsung menyimpan ke `main`. Draf tetap ada di peramban penyunting. Login tim tidak memberi izin GitHub.

**Perubahan `content/` di cabang `main` langsung tayang** dalam sekitar lima menit tanpa memasang ulang situs. Berkas yang tidak lolos pemeriksaan diabaikan, dan situs menampilkan salinan dari rilis terakhir.

- `status`: `belum-ada`, `usulan`, atau `disahkan`.
- `jenis` kegiatan: `belajar`, `penilaian`, `libur`, atau `kegiatan`.
- `kepastian` kegiatan: `tetap`, `rencana`, `konfirmasi`, `portal`, atau `lewat`.
- Kegiatan diurutkan menurut tanggal mulai.
- `kode` SOP menjadi alamat dan nama berkas, misalnya `sop-kur-06` untuk `/kurikulum/sop/sop-kur-06/`.
- Untuk SOP baru, simpan `content/sop/<kode>.json` dulu, lalu tambahkan ke `content/sop.json`.
- SOP baru langsung bisa dibuka. Alamatnya baru punya halaman sendiri untuk mesin pencari setelah rilis berikutnya.

## Kalender interaktif

Di [kalender](https://curriculum.irsyads.com/kurikulum/kalender/), pilih bulan dan jenis agenda. Pilih tanggal untuk melihat seluruh kegiatan hari itu, termasuk kegiatan yang dimulai pada hari sebelumnya. Tombol panah memindahkan fokus antartanggal. Enter membuka detail dan Esc menutupnya. Penanda hari ini mengikuti WIB. Tampilan **Daftar** menyediakan pilihan semua bulan dan kegiatan yang sudah lewat.

Dalam tampilan **Bulan**, angka kecil berwarna hijau menunjukkan tanggal Hijriah. Nama bulan tersedia dalam bahasa Indonesia dan Arab. Tanggal pendamping memakai tabel Ummulqura dalam pustaka Rust `hijridate`. Tanggal di luar rentang tabel tidak ditampilkan. Jadwal madrasah tetap memakai tanggal Masehi di `content/kalender.json`. Penetapan hari raya di Indonesia bisa berbeda. Teks Arab pada PDF menggunakan Amiri dengan pembentukan huruf oleh Rustybuzz.

Tampilan **Tahun** memuat semua bulan dalam kalender. Pilih nama bulan untuk membuka kalender bulanan, atau buka jumlah agenda di bawah setiap bulan. Panduan di bagian bawah menjelaskan warna, singkatan dan cara menyimpan jadwal. Ilustrasi ujian, pembelajaran, kegiatan dan libur mengikuti agenda hari itu. Simbol yang berjatuhan saat ujian hanya dekorasi. Kontrol animasi menyimpan preferensi pada perangkat dan menghormati pengaturan pengurangan gerak.

**Unduh kalender** membuat berkas di peramban dari data publik yang sedang tampil. Semua jenis agenda disertakan.

- **Poster merah** memuat 14 bulan pada satu lembar A3 tegak berilustrasi. **Poster klasik** memakai satu lembar A3 mendatar berlatar putih. Setiap bulan dilengkapi keterangan di bawahnya.
- **A4 tahunan** membagi rentang tersebut menjadi dua halaman mendatar dengan kolom catatan. Keduanya memuat panduan di bawah dan kode QR ke kalender daring. Jika kelak data bertambah, agenda yang tidak muat dilanjutkan di petak atau halaman berikutnya.
- **Bulan terpilih** dan **Seri bulanan** memuat kalender Masehi dan Hijriah ukuran A4 tegak. Agenda dan statusnya terletak di bawah tanggal. **Paket lengkap** memuat halaman tahunan A4 diikuti rincian setiap bulan.
- **iCalendar** berisi acara sepanjang hari dengan rincian waktu pada catatan. Impor berkas merupakan salinan jadwal saat diunduh. Ambil ulang jika ada perubahan. Periksa status pengesahan sebelum menggunakan jadwal.

Unduhan dibuat oleh Rust di peramban. Fitur ini tidak memerlukan akun, API tambahan, atau penyimpanan dokumen di server.

## Menjalankan

Perlu Rust dengan target `wasm32-unknown-unknown` dan [Trunk](https://trunkrs.dev).

```sh
cargo test --locked
trunk serve                      # http://127.0.0.1:4590/kurikulum/
trunk build --release
cargo run --bin kemas -- dist rilis
```

`rilis` harus folder baru. Hasilnya berkas statis dengan satu berkas HTML untuk setiap alamat.

## Lisensi

Huruf Plus Jakarta Sans dan Playfair Display memakai SIL Open Font License; teksnya ada di `assets/fonts`. Kode dan isi lain belum diberi lisensi.
