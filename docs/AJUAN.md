# Ajuan, laporan, dan catatan mengajar

Alamat: `/kurikulum/ajuan/`. Memakai akun Ruang tim.

Untuk membuat draf dan menelusuri catatan, lihat [Jurnal mengajar dan Buku kerja guru](RUANG_GURU.md).

## Alur

1. Pilih **Buat ajuan**, isi formulir, lalu **Kirim ajuan**. Sistem memberi nomor, misalnya `AJ-0007`.
2. Pakai **WhatsApp** atau **Email** untuk mengabari. Aplikasi terbuka dengan pesan yang sudah terisi, dan pengguna sendiri yang menekan kirim. Pesan hanya memuat jenis, nomor, status, dan tautan.
3. Penerima menekan tautan, masuk bila perlu, lalu langsung sampai di ajuan itu.
4. Pemutus memilih **Setujui**, **Minta revisi**, atau **Tolak**. Revisi dan penolakan wajib beralasan.

Setiap perubahan tersimpan di riwayat. Tidak seorang pun dapat memutus ajuannya sendiri; ajuan Wakakur diputus Kepala Madrasah atau administrator lain.

## Jenis dan pemutus

| Jenis | Dasar | Pemutus |
| --- | --- | --- |
| Izin tidak mengajar | SOP 08 | Wakakur, sekaligus menunjuk guru pengganti |
| Tukar jam atau rolling mapel | SOP 03 | Rekan bersedia, lalu Wakakur |
| Perubahan jadwal tetap | SOP 03 | Wakakur |
| Pesan ruang atau laboratorium | SOP 12 | Koordinator atau Wakakur |
| Klinik pembelajaran | SOP 17 | Koordinator atau Wakakur |
| Asesmen susulan, remedial, pengayaan | SOP 27 | Wakakur |
| Izin dan dispensasi | SOP 09 | Wakakur, lalu Kepala Madrasah |
| Izin latihan lomba berkala | SOP 39 | Wakakur, lalu Kepala Madrasah |
| Pemanggilan murid | SOP 21 | Koordinator atau Wakakur |
| Perbaikan nilai | SOP 24 | Wakakur |
| Telaah soal | SOP 23 | Penelaah yang dipilih |
| Pengesahan perangkat ajar | SOP 02 | Wakakur, lalu Kepala Madrasah |
| Buku Kerja 3, ringkasan proses dan asesmen | Rujukan SOP 23 | Wakakur (usulan) |
| Buku Kerja 4, evaluasi diri | Rujukan SOP 43 | Langsung tercatat (usulan) |
| Permintaan tanda tangan | – | Penanda tangan yang dipilih |
| Izin membaca buku pustaka | – | Wakakur; admin menetapkan izinnya secara terpisah |
| Permohonan surat | – | Wakakur, lalu Kepala Madrasah |
| Kegiatan luar kelas atau kokurikuler | SOP 13 | Wakakur, lalu Kepala Madrasah |
| Serah terima tugas | SOP 46 | Penerima bersedia, lalu Wakakur |
| Lapor kejadian | SOP 07 | Koordinator atau Wakakur |
| Jurnal mengajar, catatan piket | SOP 06, 07 | Langsung tercatat |

Administrator memiliki wewenang yang sama dengan Wakakur. Sistem belum mempunyai peran guru piket atau kepala laboratorium. Untuk sementara pemanggilan murid dan pemesanan ruang diperiksa koordinator atau Wakakur.

**Permintaan tanda tangan** hanya mencatat permintaan dan jawabannya. Untuk menandatangani PDF langsung di web, pakai [Tanda tangan dokumen](TANDA_TANGAN.md) di `/kurikulum/ttd/`.

## Siapa yang dapat melihat

Pengaju, rekan atau pelaksana yang ditunjuk, Wakakur, Kepala Madrasah, dan administrator. Koordinator hanya melihat jenis yang dapat ia putus. Akun lain mendapat jawaban "tidak ditemukan".

Tulis kode murid, bukan nama. Jangan mencantumkan diagnosis atau nilai.

## Nomor WhatsApp dan email tujuan

Administrator mengisinya lewat **Ajuan › Atur WhatsApp dan email**. Keduanya tersimpan di basis data, bukan di repositori, dan terlihat oleh staf yang sudah masuk. Bila kosong, pengguna memilih kontak sendiri.

## Kode

- `shared/ajuan.rs`: jenis, kolom, alur, izin, dan tesnya. Tambahkan jenis baru di `JENIS`; formulirnya mengikuti.
- `edge/src/pengajuan.rs` dan `server/src/pengajuan.rs`: penyimpanan.
- `src/ajuan.rs`: tampilan.
- Tabel baru: `ajuan`, `ajuan_log`, dan `setelan`. Tabel lama tidak berubah dan migrasi Durable Object tetap `v1`.
