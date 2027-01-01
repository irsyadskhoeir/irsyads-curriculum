# Rancangan tanda tangan dokumen lewat web

Rancangan: Claude. Pelaksana: Antigravity. Peninjau: Claude dan GPT.

## Tujuan

Staf mengunggah PDF, menentukan siapa yang menandatangani dan urutannya, lalu setiap penanda tangan membuka tautan, membaca dokumen, dan menandatangani dari HP atau laptop. Hasilnya PDF bertanda tangan dengan lembar pengesahan dan kode pemeriksaan.

Ini **tanda tangan elektronik internal madrasah, bukan tanda tangan tersertifikasi**. Tulis kalimat itu di halaman dan di lembar pengesahan. Dokumen yang mensyaratkan sertifikat elektronik tetap memakai penyelenggara resmi. Jangan menulis klaim "sah secara hukum".

## Alur

`Draf` → `Menunggu` → `Selesai`. Jalan lain: `Ditolak` (oleh penanda tangan, wajib beralasan) dan `Dibatalkan` (oleh pembuat, hanya sebelum `Selesai`).

1. **Buat.** Judul (3–160 huruf), jenis, rujukan ajuan opsional (misalnya `AJ-0007`), dan 1–6 penanda tangan berurutan. Setiap penanda: id akun aktif dan sebutan jabatan (2–80 huruf). Satu akun hanya sekali.
2. **Unggah PDF**, paling besar 5 MB, diawali `%PDF-`, tidak terenkripsi (termasuk sandi kosong), tidak terpotong, belum bertanda tangan digital, paling banyak 60 halaman. PDF berisi skrip, tindakan otomatis, formulir XFA, lampiran, atau media ditolak. Tautan biasa dan gambar pindaian diterima. Server menghitung SHA-256. Berkas hanya dapat diganti selama `Draf`.
3. **Kirim.** Isi dan berkas terkunci. Giliran jatuh ke penanda pertama.
4. **Tanda tangan.** Hanya akun yang mendapat giliran. Kirim: `revision`, `sha256` dokumen yang dibaca, `password` (diperiksa ulang di server lewat `check_password`), `setuju: true`, `goresan`, dan `letak`. Server menolak bila revisi atau hash berbeda.
5. **Selesai.** Setelah tanda tangan terakhir, server membuat PDF akhir, menghitung SHA-256-nya, dan menyimpannya di R2.

## Goresan berupa garis, bukan gambar

Tanda tangan disimpan sebagai garis vektor: paling banyak 40 garis dan 1.500 titik, setiap titik `[x, y]` bilangan bulat 0–1000. Total JSON paling besar 24 KB. Garis digambar di PDF sebagai lintasan. Dengan cara ini tidak ada dekoder gambar, hasil tetap tajam, dan ukuran permintaan kecil. Goresan **tidak** disimpan untuk dipakai ulang pada dokumen lain, dan dihapus dari basis data saat dokumen selesai, ditolak, atau dibatalkan.

## Letak

`{"halaman": n, "x": .., "y": .., "lebar": ..}` dengan pecahan 0–1 dari ukuran halaman, titik nol di kiri atas. `halaman: 0` berarti lembar pengesahan dan menjadi pilihan awal. Perhatikan `MediaBox` yang diwariskan dari induk dan `Rotate`.

## Lembar pengesahan

Halaman A4 di akhir PDF: judul, kode, SHA-256 dokumen asal, tabel penanda (nama, jabatan, waktu WIB, goresan), kode pemeriksaan, alamat periksa, dan kode QR berupa kotak vektor. Fon bawaan PDF (Helvetica, `WinAnsiEncoding`). Huruf di luar WinAnsi diganti dengan aman.

## Pemeriksaan umum

`/kurikulum/cek/?k=<kode>` tanpa masuk. Kode 32 heksadesimal acak. Jawaban hanya memuat: kode dokumen, status, SHA-256 asal dan akhir, serta daftar jabatan dan waktu tanda tangan. Jabatan diketik bebas, jadi halaman ini hanya memakai label umum seperti "Kepala Madrasah" atau "Penanda tangan". **Tidak memuat judul, nama orang, isi, atau tautan berkas.** Pengunjung dapat memilih PDF di perangkatnya; SHA-256 dihitung di browser dan berkas tidak diunggah.

## API

Semua di `/kurikulum/api/ttd`, mengikuti pemeriksaan `x-ruang`, asal, sesi, dan CSRF yang sudah ada di `RuangTim::handle`.

| Metode | Jalur | Isi |
| --- | --- | --- |
| GET | `ttd` | Daftar dokumen yang boleh dilihat pengguna |
| POST | `ttd` | Buat draf |
| GET | `ttd/{id}` | Rincian dan jejak |
| POST | `ttd/{id}/berkas` | Isi mentah `application/pdf`, batas 5 MB khusus jalur ini |
| GET | `ttd/{id}/asal`, `ttd/{id}/akhir` | PDF |
| POST | `ttd/{id}` | `aksi`: `kirim`, `tanda`, `tolak`, `batal` |
| GET | `ttd/cek?k=` | Pemeriksaan umum tanpa sesi |

Yang boleh melihat dokumen: pembuat, para penanda, `kepala`, `wakakur`, dan `admin`. Yang lain menerima 404, bukan 403, supaya keberadaan dokumen tidak bocor.

## Penyimpanan

- SQLite Durable Object, tabel baru saja: `ttd(id, kode UNIQUE, cek UNIQUE, data)` dan `ttd_log(id, ttd, data)`. Pakai `CREATE TABLE IF NOT EXISTS`. Jangan mengubah atau menghapus tabel lama. Tidak ada kelas Durable Object atau migrasi baru.
- Setiap baris log memuat hash baris sebelumnya, sehingga perubahan jejak dapat ketahuan. Kata sandi, goresan, dan isi dokumen tidak masuk log.
- R2 lewat binding `BAHAN`: `ttd/{id}/asal-<sha256>.pdf` dan `ttd/{id}/akhir-<sha256>.pdf`. Objek lama tidak ditimpa.
- Baca dan tulis R2 bersifat asinkron. Setelah menunggu R2, periksa ulang sesi, revisi, dan giliran sebelum menulis SQLite. Sebelum mengirim PDF, periksa ulang akun, izin, dan berkas yang berlaku.
- Objek R2 yang tersimpan tetapi gagal dicatat tidak dihapus otomatis. Kuncinya memakai SHA-256, jadi unggahan ulang berkas asal memakai objek yang sama. Berkas akhir bisa mendapat objek baru karena waktu pengesahannya berbeda. Log Worker mencatat nomor dokumennya.
- Daftar dokumen disaring di SQL dan tidak memuat goresan. Waktu tanda tangan terakhir di PDF sama dengan waktu di basis data.

## Berkas

| Berkas | Isi |
| --- | --- |
| `shared/ttd.rs` | Tipe, validasi, dan perpindahan tahap. Murni, tanpa `worker` |
| `shared/cap.rs` | `lopdf`: memberi goresan dan lembar pengesahan. Murni: `&[u8]` masuk, `Vec<u8>` keluar |
| `edge/src/ttd.rs` | `impl Board` dan penanganan R2 |
| `src/ttd.rs` | Halaman `/kurikulum/ttd/` dan `/kurikulum/cek/` (Leptos) |
| `ttd.css` | Gaya, memakai variabel warna yang sudah ada |

Pengait yang boleh disentuh: `edge/schema.sql`, `edge/src/lib.rs`, `edge/Cargo.toml`, `src/lib.rs`, `src/halaman.rs`, `index.html`, `Cargo.toml`, `server/Cargo.toml`, `server/src/main.rs` (hanya memuat modul untuk tes). Selain itu jangan diubah.

## Tampilan

- HP 390 px lebih dulu. Kotak goresan minimal tinggi 180 px, `touch-action: none`, memakai Pointer Events, ada tombol **Ulangi** dan **Urungkan**.
- Pilihan tanpa menggambar: ketik nama, lalu nama itu dipakai sebagai tanda tangan teks. Ini diperlukan pengguna papan ketik dan pembaca layar.
- Tombol **Tanda tangani** baru aktif setelah dokumen dibuka, kotak persetujuan dicentang, goresan terisi, dan sandi ditulis.
- Letak dipilih lewat nomor halaman dan sembilan posisi. Posisi yang sudah dipakai penanda lain terkunci; server juga menolak letak yang bertumpuk. Tanpa penampil PDF JavaScript.

## Uji yang wajib ada

`shared/ttd.rs`: urutan giliran, bukan giliran, tanda tangan dua kali, revisi lama, hash berbeda, penanda ganda, akun nonaktif, tolak tanpa alasan, batal setelah selesai, batas garis dan titik.

`shared/cap.rs`: PDF satu dan banyak halaman, `MediaBox` warisan, halaman diputar, PDF rusak dan terenkripsi ditolak tanpa panik, jumlah halaman akhir bertambah satu, hasil dapat dibuka ulang oleh `lopdf`.

## Larangan

Ikuti `AGENTS.md`. Semua Rust, tanpa pustaka JavaScript. Tanpa data pribadi, rahasia, atau nama orang asli di kode dan tes. Jangan `git push`, menggabung, atau memasang ke Cloudflare. Tanpa `unsafe`, dan jangan `unwrap` pada masukan pengguna.
