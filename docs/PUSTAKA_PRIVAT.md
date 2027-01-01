# Pustaka privat

Halaman `/kurikulum/pustaka/` adalah katalog. Isi buku tidak pernah dikirim dari situs, Worker, R2, atau server lokal. Pembaca yang berizin diarahkan ke Google Drive, lalu Google Drive memeriksa izinnya sekali lagi.

## Yang dilihat pengunjung

| Pengunjung | Tombol | Jawaban server untuk `api/pustaka/{buku}/baca` |
| --- | --- | --- |
| Umum | Masuk untuk membaca | 401 |
| Staf yang belum mengganti sandi awal | Masuk untuk membaca | 403 |
| Staf tanpa izin buku | Ajukan akses | 403 |
| Staf berizin, tautan belum dipasang | Dokumen sedang disiapkan | 404 |
| Staf berizin, tautan siap | Baca Buku | 302 ke penampil Google Drive |

Nilai `{buku}` adalah `1` sampai `6` atau `gabungan`. Izin diperiksa sebelum keadaan tautan, jadi staf tanpa izin tidak mengetahui buku mana yang tautannya sudah terpasang. Semua jawaban memakai `Cache-Control: private, no-store` dan `Referrer-Policy: no-referrer`.

**Ajukan akses** membuka formulir "Izin membaca buku pustaka" pada modul Ajuan. Persetujuannya tidak membuka akses. Admin tetap menetapkan izin situs dan izin Google Drive.

## Edisi

Katalog menampilkan edisi R37 beserta jumlah halamannya. Saat edisi berganti, ubah `EDISI`, `HAL_TERPADU`, dan `hal` di `src/pustaka.rs`. Status tetap telaah internal dan usulan sampai ada pengesahan resmi. Folder cetak A4 tidak ditautkan dari situs.

## Menetapkan izin

Sejak awal semua buku tertutup untuk semua akun, termasuk admin. Admin membuka Pustaka dan mengisi bagian **Izin membaca**. Aturannya ada di [Kebijakan akses buku](KEBIJAKAN_AKSES_BUKU.md). Setiap penyimpanan menjadi baris baru di tabel `pustaka` beserta nomor akun admin dan waktunya, sehingga riwayat izin tidak hilang.

## Konfigurasi tautan

Server membaca ID berkas dari konfigurasi privat berikut. Contoh di bawah bukan ID asli.

```text
GDRIVE_BUKU_01 = ID file Buku I
GDRIVE_BUKU_02 = ID file Buku II
GDRIVE_BUKU_03 = ID file Buku III
GDRIVE_BUKU_04 = ID file Buku IV
GDRIVE_BUKU_05 = ID file Buku V
GDRIVE_BUKU_06 = ID file Buku VI
GDRIVE_BUKU_GABUNGAN = ID file buku gabungan
```

- Isi ID saja, bukan alamat lengkap. Server menerima 20 sampai 100 karakter huruf, angka, `-`, dan `_`, lalu membentuk sendiri alamat `https://drive.google.com/file/d/ID/view`. Nilai lain diperlakukan sebagai belum tersedia.
- Pada Worker, simpan sebagai secret milik `irsyadskhoeir-curriculum-rust` dan sebutkan konfigurasi produksi yang sebenarnya. Wrangler meminta nilainya secara interaktif, jadi nilai tidak masuk riwayat perintah.

  ```sh
  wrangler secret put GDRIVE_BUKU_01 -c KONFIGURASI_PRODUKSI.toml
  ```

  Setiap perubahan secret membuat deployment baru. Catat versi aktif sebelumnya dan lakukan pada jadwal rilis. Jangan mengubah secret lain.
- Pada server lokal, atur variabel lingkungan dengan nama yang sama sebelum `serve`.
- Jangan menulis ID di repositori, `content/`, HTML, CSS, WebAssembly, LocalStorage, log, atau percakapan. ID hanya penunjuk. Perlindungan utamanya adalah akses **Dibatasi** di Google Drive.

## Berkas lama

`api/media/` hanya melayani daftar yang disebut di `shared/pustaka.rs`: `sop.json`, `paparan.json`, `paparan.pdf`, `audit.pdf`, `formulir.zip`, dan `F-01.pdf` sampai `F-31.pdf`. Nama lain dijawab 404 untuk semua metode, termasuk permintaan sebagian berkas, walaupun berkasnya masih ada di penyimpanan. Dengan demikian `buku.pdf`, `cetak.pdf`, `prosedur.pdf`, dan `buku-1.pdf` sampai `buku-6.pdf` tidak dilayani lagi. Berkas asli di R2 tidak dihapus.

Lampiran di daftar itu terbuka bagi semua staf yang sudah masuk. Jangan memasukkan isi buku ke dalamnya.

## Syarat rilis

1. Tujuh berkas sudah berada di Google Drive sesuai [panduan Google Drive](GOOGLE_DRIVE_SETUP.md), dan diuji dengan akun berizin serta akun tanpa izin.
2. Pemilik menyetujui matriks izin dan rilisnya.
3. Secret terpasang pada Worker yang benar.
4. Pemeriksaan pada [panduan Cloudflare](CLOUDFLARE.md) lulus.

Jika perlu kembali ke versi sebelumnya, ingat bahwa versi tanpa pustaka ini melayani lagi buku kepada semua staf yang sudah masuk. Lebih aman memasang versi perbaikan daripada kembali. Jika terpaksa kembali, siapkan versi yang tetap memuat daftar izin `api/media/`.

### Pencabutan izin dan pemeriksaan berkas

Saat akun dinonaktifkan, diaktifkan kembali, atau berganti peran, izin khusus
akun untuk semua jilid dan gabungan dicabut dalam transaksi yang sama.
Izin dari peran yang aktif tetap berlaku. Periksa kedua jenis izin saat
mencabut akses. Muat ulang matriks sebelum menyimpan jika ada konflik revisi.
Pencabutan di portal tidak membatalkan izin Drive atau menutup dokumen yang
sudah terbuka. Cabut pula izin pada file, folder induk, dan grup di Google Drive.

Gunakan tujuh ID berbeda. Konfigurasi ganda menutup akses ke berkas yang
bertumpang tindih. Verifikasi judul setiap tujuan dengan akun uji sebelum rilis.
Gunakan akses umum Terbatas, berikan hak Pelihat hanya pada file yang sesuai
dan nonaktifkan unduh, cetak, serta salin bagi pelihat dan pemberi komentar.
Periksa dengan akun berizin dan tanpa izin, termasuk akses langsung ke file.
Jangan memberikan akses folder jika izin tiap jilid berbeda. Tidak ada cara
menjamin pembaca tidak mengambil tangkapan layar.
