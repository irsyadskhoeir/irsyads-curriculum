# Jurnal mengajar dan buku kerja guru

Halaman ini memakai akun Ruang tim. Pilih **Jurnal** atau **Buku kerja** di bilah Ruang tim. Keduanya juga dapat dibuka melalui direktori layanan dan pilihan **Buat ajuan**.

| Halaman | Yang dapat dilakukan |
| --- | --- |
| `/kurikulum/jurnal/` | Catat pertemuan reguler atau pengganti, kelas, mapel, jam, tujuan, kegiatan, jumlah hadir, refleksi, dan tindak lanjut. Cari berdasarkan bulan atau kata kunci. |
| `/kurikulum/buku-kerja/` | Buat dan pantau perangkat ajar, ringkasan pembelajaran, serta evaluasi diri. Cari berdasarkan status atau kata kunci. |

## Mengisi dan meninjau

1. Pilih jenis catatan. Gunakan **Simpan draf** untuk melanjutkan nanti. Draf disimpan di server hanya saat diminta. Batasnya 30 draf per akun untuk kedua halaman. Buka **Draf saya** untuk menyunting atau menghapus. Jika draf diubah di tab lain, buka kembali versi terbaru.
2. Periksa isian. Gunakan jumlah dan ringkasan kelas. Jangan menulis nama murid, nomor induk, diagnosis, kontak pribadi, atau nilai per murid. Untuk dokumen terpisah, pakai tautan HTTPS dengan akses terbatas. Hak baca diperiksa oleh layanan penyimpan dokumen. Sistem tidak mengunggah, memeriksa izin berbagi, atau mengubah izin berkas tersebut.
3. Pilih **Catat sekarang** atau **Kirim untuk diperiksa**. Konfirmasikan hanya jika siap dibaca pengelola dan Kepala. Setelah berhasil, catatan mendapat nomor Ajuan. Draf yang bersangkutan dihapus dalam transaksi yang sama. Jika validasi gagal, versi draf yang terakhir disimpan tetap tersedia.
4. Buka **Rincian dan riwayat** untuk mengikuti perubahan. Revisi catatan terkirim melalui Ajuan. Pengelola dan Kepala dapat memilih **Semua guru** lalu **Cari**. Hanya tindakan yang diizinkan untuk tahap dan peran saat itu yang dapat dijalankan.
5. **Cetak halaman** mencetak hasil jurnal pada halaman yang sedang dibuka, maksimal 30 entri. Draf dan formulir tidak ikut dicetak. Gunakan perangkat tepercaya dan simpan hasil cetak secara terbatas.

## Alur dan batas akses

- Jurnal (SOP-KUR-06, F-02) langsung tercatat. Jurnal dan pengesahan perangkat yang sebelumnya dikirim melalui Ajuan Rust muncul di riwayat yang sama.
- Buku Kerja 1 dan 2 tetap satu pengajuan perangkat ajar (SOP-KUR-02, F-01). Untuk guru, pemeriksaan Wakakur dilanjutkan pengesahan Kepala. Ceklis 12 komponen membantu pemeriksaan mandiri berdasarkan bagian peralatan dan perlengkapan. Ceklis tidak menentukan kelulusan.
- Usulan alur Buku Kerja 3 adalah pemeriksaan ringkasan proses dan asesmen oleh Wakakur. Buku Kerja 4 berupa evaluasi diri dan rencana tindak lanjut yang langsung tercatat. Rujukan SOP-KUR-23 dan SOP-KUR-43 memberi konteks kegiatan. Kedua alur ini perlu dikonfirmasi sekolah.
- Draf hanya tersedia bagi penulis melalui aplikasi. Setelah dikirim, guru dan koordinator melihat catatan masing-masing. Admin, Wakakur, dan Kepala dapat melihat catatan terkirim semua guru. Aturan pengganti Wakakur oleh Admin, pengajuan oleh pengelola, dan larangan memutus pengajuan sendiri mengikuti [Ajuan](AJUAN.md).
- Saat sesi Ruang tim berubah melalui masuk, keluar, atau ganti sandi, tab jurnal dan buku kerja menerima pemberitahuan kosong melalui BroadcastChannel jika didukung peramban. Halaman memeriksa sesi ke server dan menutup data jika sesi berubah atau tidak dapat dipastikan. Pemeriksaan juga berjalan saat kembali fokus dan setiap menit selama tab aktif. Simpan draf sebelum berpindah perangkat atau keluar.
- Halaman ini tidak membaca daftar murid, rincian presensi, asesmen individual atau rapor. Menulis nama kelas tidak memberi hak ke data murid. Tidak ada impor dari portal lama, perubahan pada pustaka, atau perubahan login.

## Catatan teknis

`POST /kurikulum/api/guru` memerlukan sesi aktif Ruang tim, penanda aplikasi dan token CSRF. Gunakan aksi `daftar`, `simpan` atau `hapus`. Pencarian berlangsung di server. Pengguna biasa tidak dapat meminta lingkup semua guru. Daftar menggunakan urutan nomor Ajuan menurun dengan penanda `sebelum`. Penyimpanan ulang draf memeriksa pemilik, jenis dan revisi.

Axum dan Worker memakai logika Rust yang sama di `shared/guru.rs`. Skema SQLite menambahkan tabel `guru_draf` dan indeks secara idempoten. Worker memakai binding Durable Object `TIM` yang ada. Tidak ada binding, bucket, rahasia, migrasi kelas Worker, atau rute domain baru. Pertahankan ID objek yang sudah dipakai. Uji skema pada salinan terisolasi sebelum rilis. Jika perlu kembali ke versi sebelumnya, pertahankan tabel dan catatan.

Jalankan `cargo test --locked -p ruang-kurikulum uji_guru` untuk memeriksa kepemilikan, sesi, validasi, konflik revisi, pemisahan draf, penelusuran, paginasi dan pengesahan. Dalam uji peramban, periksa juga tema terang dan gelap, layar 390 piksel, cetak tanpa draf, tombol kembali, serta penguncian setelah sesi berakhir.
