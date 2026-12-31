# Irsyads Curriculum

Portal kurikulum MA ICN di jalur `/kurikulum/`. Antarmuka Leptos dikompilasi ke WebAssembly. Server Rust menggunakan Axum dan SQLite. Trunk membuat berkas pemuat WebAssembly secara otomatis. Pengembangan dan pengemasan tidak memerlukan Node.js, React, Remotion, atau kode JavaScript buatan pengembang.

Repositori ini publik. Penayangan ke domain utama merupakan keputusan pemilik. Baca [aturan kerja](AGENTS.md), [panduan layanan](docs/RUANG_TIM.md) dan [peta situs](docs/PETA_SITUS_TAYANG.md).

## Ruang publik dan internal

| Jalur | Fungsi |
| --- | --- |
| `/kurikulum/` | Beranda, akses cepat dan agenda terdekat menurut waktu Jakarta |
| `/kurikulum/kalender/` | Kalender yang dapat disaring berdasarkan bulan dan jenis kegiatan |
| `/kurikulum/sop/` | Pencarian kode, kejadian, bidang atau formulir |
| `/kurikulum/sop/sop-07/` | Contoh halaman prosedur. Langkah lengkap diambil setelah login |
| `/kurikulum/pustaka/` | Katalog buku dengan unduhan untuk tim |
| `/kurikulum/tim/` | Login, akun, pemantauan, pengajuan, tinjauan dan pelaporan |
| `/kurikulum/paparan/` | Presentasi raker untuk tim dengan navigasi papan ketik |

Kalender memuat 146 entri dari **Kalender Akademik MA ICN 2026/2027, Master v4.3, 30 Desember 2026**. Katalog memuat 47 prosedur berdasarkan **Buku III, R36a**. Keduanya ditandai sebagai usulan. Sebutan arsip, rencana, konfirmasi dan tetap di setiap kegiatan mengikuti bahan sumber. Rincian SOP, formulir, bahan rapat, data kerja serta akun disimpan terpisah dari kode publik.

## Menjalankan

Pasang Rust stabil, target WebAssembly, kompiler C untuk SQLite dan Trunk. Versi yang diuji adalah Trunk 0.22.3. Jalankan perintah di akar repositori.

```sh
rustup show
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
trunk build --release
cargo run --locked --bin kemas -- dist rilis
cargo build --release --locked -p ruang-kurikulum
./target/release/ruang-kurikulum init data/akses-awal.txt
./target/release/ruang-kurikulum serve --local-http
```

Buka http://127.0.0.1:3100/kurikulum/ dan pilih **Masuk tim**. Baca berkas akses secara pribadi. Ganti sandi lalu hapus berkas sementara. Jalankan `init` hanya sekali per basis data dan gunakan folder keluaran baru untuk setiap eksekusi `kemas`. Tanpa paket internal, layanan membuat ruang kerja kosong dan akun dapat mengisi data melalui menu masing-masing.

Untuk pengembangan tampilan publik saja, `trunk serve` melayani http://127.0.0.1:4590/kurikulum/. Penggunaan fitur bersama memerlukan server Axum. Jangan menggunakan `dist` sebagai direktori produksi karena alamat halaman dibuat pada langkah `kemas`.

## Perawatan

- Tetapkan jalur di `src/lib.rs` dan `Trunk.toml` secara konsisten. Jalur di server dan tautan aplikasi menggunakan awalan yang sama.
- Perbarui data publik di `content/kalender.json` dan `content/sop.json` dari sumber yang ditunjuk pemilik. Status yang tersedia adalah `belum-ada`, `usulan`, dan `disahkan`. Urutkan tanggal kalender menurut waktu mulai. Kode SOP menjadi bagian dari URL.
- Struktur dan uji data ada di `src/data.rs`, penelusuran di `src/cari.rs`. Untuk menguji variasi pencarian tambahan, arahkan `KASUS_SOP` ke berkas JSON lokal berisi pasangan frasa dan nomor SOP. Angka 0 berarti tidak ada kecocokan.
- Komponen tampilan ada di `src/halaman.rs`, `src/tim.rs` dan `src/presentasi.rs`. Aturan otorisasi berada di `server/src`. Periksa kembali akses semua peran setelah perubahan.
- Plus Jakarta Sans dan Playfair Display memakai SIL Open Font License di `assets/fonts`. Kode serta isi lainnya belum diberi lisensi.
