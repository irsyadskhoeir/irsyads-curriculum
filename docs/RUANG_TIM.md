# Ruang tim dan pemasangan internal

## Penggunaan

Pilih **Masuk tim**, lalu masuk dengan nama pengguna dan sandi sementara. Ganti sandi awal dalam 15 menit. Sandi sementara berlaku tujuh hari, sesi biasa berlaku 12 jam. Gunakan satu akun per orang. Administrator membuka **Kelola akun** untuk menambah atau menonaktifkan akun, menetapkan peran, dan mengatur ulang sandi. Salin sandi sementara saat ditampilkan, lalu sampaikan secara pribadi.

| Peran | Wewenang |
| --- | --- |
| Administrator | Mengelola akun, seluruh jenis catatan dan penugasan |
| Wakakur | Mengelola program, evaluasi, kebutuhan, hasil raker dan penugasan |
| Koordinator | Membuat program, evaluasi dan kebutuhan, serta menyunting catatan dalam lingkupnya yang dibuat sendiri atau ditugaskan |
| Guru | Membuat evaluasi dan kebutuhan, serta menyunting catatan dalam lingkupnya yang dibuat sendiri atau ditugaskan |
| Kepala Madrasah | Memeriksa pengajuan, meminta revisi, menyetujui dan membuka kembali keputusan dengan catatan |

Semua akun aktif setelah penggantian sandi awal dapat membaca dokumen, riwayat dan draf, berkomentar serta mengunduh CSV. Batasi pembuatan akun untuk staf berwenang. Hindari data pribadi dan nilai perorangan. Gunakan rujukan bukti yang izin aksesnya sudah diatur.

1. Pilih **Program** dan buka catatan untuk memeriksa penanggung jawab, tenggat, pelaksanaan serta bukti. Gunakan **Tambah evaluasi** untuk menautkan temuan ke program tersebut.
2. Untuk **Kebutuhan**, isi rincian, biaya jika diketahui, dan butir pemeriksaan yang tersedia. Pada **Hasil raker**, isi status pembahasan, rumusan, tanggal, bukti, pelaksana, tenggat dan tindak lanjut.
3. Simpan draf, lalu ajukan. Kepala Madrasah memberi catatan dan memilih **Setujui** atau **Minta revisi**. Persetujuan internal tetap memerlukan dokumentasi resmi sesuai tata kelola madrasah.
4. Setelah disetujui, petugas yang ditunjuk termasuk guru atau koordinator dapat mengirim persentase dan bukti pelaksanaan secara terpisah. Hanya Kepala Madrasah yang dapat membuka kembali rumusan. Riwayat sebelumnya tetap ada.
5. Pemantauan memeriksa perubahan setiap 10 detik saat halaman aktif. Gunakan pintasan tugas, pengajuan, tindak lanjut dan tenggat untuk memfilter. Jika versi berubah saat penyuntingan, salin isian dan muat ulang versi terbaru sebelum menggabungkan perubahan.
6. Pada paparan, gunakan tombol panah atau Page Up dan Page Down, F untuk layar penuh, N untuk catatan dan Esc untuk menutup catatan. Preferensi animasi dan pilihan ASAS disimpan per akun di peramban. Bagian penutup menampilkan status agenda dari database. Angka paparan lainnya mengikuti naskah sumber.

## Struktur pemasangan lokal dengan Axum

Untuk Worker produksi ikuti [panduan Cloudflare](CLOUDFLARE.md). Kedua server menyimpan data secara terpisah.

- `rilis/kurikulum` berisi keluaran publik dari Trunk dan kemas. `RUANG_STATIC` dapat menunjuk ke jalur lain.
- `private` berisi bahan internal. `RUANG_PRIVATE` mengatur lokasinya. Bila paket disediakan, letakkan sebelum menjalankan init. Berkas `private/seed.json` memuat kelompok program, agenda dan need. Data awal diimpor satu kali dalam transaksi. Perubahan setelahnya dilakukan lewat portal.
- `private/media` merupakan direktori unduhan bagi staf. Letakkan hanya berkas yang boleh dibaca seluruh tim. Berkas yang dilayani hanya audit.pdf, F-01.pdf hingga F-31.pdf, formulir.zip, sop.json, paparan.json dan paparan.pdf. Buku tidak dilayani dari sini; lihat [Pustaka privat](PUSTAKA_PRIVAT.md). Hanya pasang materi dari sumber yang dipercaya.
- `data` berisi kurikulum.sqlite3 dan berkas pendamping SQLite. Atur `RUANG_DATA` ke direktori khusus pada disk lokal persisten. Aplikasi mengatur izin folder ini ke 0700 di Unix. Jangan gunakan direktori bersama atau menaruhnya di bawah direktori publik.
- Jangan pasang root repositori atau arsip sebagai situs statis. Materi privat dan database harus terpisah dari keluaran web. Jangan berikan akses langsung ke direktori unduhan melalui proxy. Satu proses Rust dapat melayani seluruh tim pada satu server.

## Menjalankan server lokal

Jalankan dari akar proyek sesudah pengemasan. Perintah `init` hanya untuk basis data baru.

```sh
cargo build --locked --release -p ruang-kurikulum
./target/release/ruang-kurikulum init data/akses-awal.txt
./target/release/ruang-kurikulum serve --local-http
```

Buka http://127.0.0.1:3100/kurikulum/. Baca berkas akses secara pribadi dan hapus setelah berhasil mengganti sandi. Gunakan `--local-http` hanya pada loopback. Secara bawaan cookie memerlukan HTTPS. Server memakai cookie `ruang_icn` khusus jalur `/kurikulum`. Periksa akses tanpa login ke `/kurikulum/api/board` dan `/kurikulum/api/media/sop.json` yang harus menghasilkan 401, serta `/kurikulum/api/media/buku.pdf` yang harus menghasilkan 404.

## Pemulihan lokal

Jalankan dengan akun layanan dari direktori dan konfigurasi data yang sama dengan server aktif. Tentukan nama berkas baru untuk setiap perintah.

```sh
./target/release/ruang-kurikulum backup data/cadangan.sqlite3
./target/release/ruang-kurikulum reset-admin data/pemulihan.txt
```

Perintah pertama membuat cadangan konsisten melalui SQLite Online Backup. Perintah kedua hanya untuk pemulihan akun admin awal dan membatalkan sesinya. Simpan cadangan terenkripsi di lokasi terpisah. Salin juga bahan privat yang sesuai. Uji pemulihan di direktori baru sebagai kurikulum.sqlite3, periksa integritas SQLite, kosongkan sesi salinan, lalu periksa riwayat dan izin. Hentikan server sebelum menukar direktori data. Jangan menggabungkan salinan cadangan dengan WAL lama.
