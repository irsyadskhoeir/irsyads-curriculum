# Menyiapkan Google Drive untuk buku privat

Lakukan dengan akun resmi madrasah. Utamakan Google Workspace milik madrasah. Bila belum ada, buat satu akun Google khusus dokumen institusi yang dikelola jabatan, bukan akun pribadi. Kata sandi, kode, dan token tidak pernah dikirim lewat percakapan atau ditulis di repositori.

## Susunan folder

```text
MA ICN
└── KURIKULUM INTERNAL
    └── 2026-2027
        ├── 01 - Pedoman Kurikulum
        ├── 02 - Program Kalender dan Anggaran
        ├── 03 - Standar Operasional Prosedur
        ├── 04 - Instrumen dan Formulir
        ├── 05 - Program Akademik Khusus
        ├── 06 - SDM dan Beban Kerja
        ├── 07 - Buku Gabungan
        └── 99 - Arsip Pengelola
```

Bagikan berkas atau folder per buku, bukan folder utamanya. Izin pada folder induk menurun ke semua isinya. Folder arsip hanya untuk pengelola.

## Langkah untuk setiap buku

1. Buka <https://drive.google.com/> dengan akun resmi.
2. Letakkan PDF final yang sudah disetujui di folder sesuai nomornya. Jangan mengunggah draf, bahan mentah, atau data murid.
3. Klik kanan berkas, pilih **Bagikan**, lalu atur **Akses umum** ke **Dibatasi**. Jangan memilih "Siapa saja yang memiliki link", seluruh organisasi, atau "Publikasikan ke web".
4. Buka ikon roda gigi. Matikan izin mengunduh, mencetak, dan menyalin bagi Pelihat dan Pengomentar. Matikan juga izin Editor untuk mengubah akses, bila tersedia.
5. Tambahkan hanya alamat yang sudah disetujui pengelola, dengan peran **Pelihat**. Jangan menebak alamat.
6. Periksa izin turunan dari folder induk, Drive bersama, dan Google Grup. Bila ada yang tidak berhak, pindahkan berkas ke folder dengan akses terbatas.
7. Aktifkan verifikasi dua langkah pada akun pengelola dan gunakan email pemulihan resmi.
8. Salin tautan. Bentuknya `https://drive.google.com/file/d/FILE_ID/view`. Bagian `FILE_ID` diisikan ke konfigurasi server menurut [Pustaka privat](PUSTAKA_PRIVAT.md). Jangan memakai tautan unduh langsung.
9. Uji dengan dua akun. Akun berizin dapat membaca tanpa tombol unduh, cetak, atau salin. Akun tanpa izin ditolak atau ditawari meminta akses. Uji juga jendela penyamaran tanpa login.
10. Catat status dan peran pembaca setiap buku di catatan privat pengelola, bukan di repositori.

Akun Google dan akun situs terpisah. Seorang guru memerlukan keduanya untuk membaca lewat pustaka.

## Tanda air

Teks yang disarankan pada setiap halaman PDF:

```text
DOKUMEN INTERNAL MA ICN
HAK AKSES TERBATAS
DILARANG MENYEBARLUASKAN TANPA IZIN
```

Letakkan miring di tengah halaman, huruf tipis, kepekatan 6 sampai 8 persen, warna navy madrasah. Tambahkan nomor versi dan tahun pelajaran berukuran kecil di kaki halaman. Buat salinan bertanda air dari naskah yang disetujui. Naskah asli tetap di arsip pengelola.

## Fitur Google Workspace

Ketersediaan bergantung pada edisi langganan. Periksa di konsol Admin sebelum mengandalkannya, dan jangan mengubah paket atau aturan organisasi tanpa persetujuan pemilik.

| Fitur | Kegunaan |
| --- | --- |
| Tanggal berakhir akses | Izin sementara untuk panitia atau pengganti |
| Google Grup privat | Satu daftar pembaca per buku |
| Log audit Drive | Melihat siapa membuka atau mengubah izin |
| Pembatasan berbagi ke luar organisasi | Menolak akun di luar madrasah |
| Pencegahan kehilangan data dan IRM | Membatasi unduh, cetak, dan salin berdasarkan aturan |
| Akses kontekstual | Membatasi perangkat atau lokasi |

## Batas perlindungan

Mematikan unduh, cetak, dan salin tidak mencegah tangkapan layar, foto layar, perekaman, atau penyalinan manual. Pembaca yang masih punya izin Google Drive juga dapat membuka tautannya langsung tanpa melewati situs. Karena itu, berikan izin hanya kepada yang memerlukan dan cabut segera saat tidak diperlukan.
