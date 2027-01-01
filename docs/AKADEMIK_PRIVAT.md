# Akademik privat di Ruang tim

Modul ini menyediakan pencatatan semester baru oleh staf. Riwayat portal lama belum diimpor. Portal murid, pengerjaan ujian daring oleh murid, struktur rapor resmi dan tanda tangan elektronik berada di luar lingkup modul ini. Uji dengan data fiktif dahulu. Konfirmasi rumus nilai, kalender semester, format cetak dan kebijakan penyimpanan dengan madrasah sebelum memakai data nyata.

## Mulai dari kelas

1. Masuk ke **Ruang tim** dengan akun pribadi. Admin menyiapkan akun pengajar aktif. Setiap pengguna menyelesaikan penggantian sandi awal.
2. Admin atau Wakakur membuka [Kelola kelas](/kurikulum/akademik/), membuat kelas per tahun awal dan semester, lalu menambahkan mata pelajaran. Periksa ejaan sebelum menyimpan. Daftar mapel menentukan syarat pengajuan rapor.
3. Tetapkan satu wali kelas dan pengampu per kelas, semester dan mapel. Peran wali berasal dari penugasan. Hak wali dan pengampu dapat dirangkap. Jika revisi akun berubah, periksa penugasan dan tetapkan kembali setelah verifikasi. Cabut tugas yang sudah berakhir.
4. Wali atau pengelola membuka [Data murid](/kurikulum/murid/). Pakai nama dan kode lokal unik dalam kelas, tanpa identitas nasional atau kontak. Arsip menyimpan riwayat. Murid arsip tidak masuk daftar aktif, isian presensi dan nilai, atau perhitungan rapor. Riwayatnya kembali saat diaktifkan.
5. Di [Presensi](/kurikulum/presensi/), pilih mapel, tanggal dan rentang jam pelajaran (JP). Catat materi dan status setiap murid. Tombol hadir hanya mengisi status yang masih kosong. JP 1–20 pada tanggal yang sama tidak boleh tumpang tindih dalam satu kelas. Rekap menghitung JP, termasuk status terlambat sebagai kategori tersendiri.
6. Di [Asesmen](/kurikulum/asesmen/), isi judul, tanggal, jenis, bobot dan nilai. Pertanyaan dan pedoman penilaian dapat disimpan per mapel. Tambahkan soal baru jika soal yang sedang digunakan perlu direvisi.
7. Di [Rapor](/kurikulum/rapor/), pilih murid pada leger untuk meninjau rekap dan catatan. Periksa seluruh kelas sebelum mengajukan kepada Kepala. Saat diajukan, data kelas dikunci. Pengelola tetap dapat mencabut atau memberi penugasan. Kepala dapat mengesahkan atau meminta revisi dengan alasan. Revisi setelah pengesahan membatalkan status pengesahan dan memerlukan pengajuan ulang.

## Akses yang diperiksa server

| Pengguna | Akses |
| --- | --- |
| Admin dan Wakakur | Semua kelas, penugasan, data, soal, nilai dan pengajuan. Pengesahan khusus Kepala. |
| Guru atau koordinator dengan tugas mapel | Daftar murid aktif kelas terkait. Baca dan tulis presensi, asesmen dan bank soal sebatas mapel yang diampu. |
| Pengajar dengan tugas wali | Kelola daftar kelas, lihat presensi dan nilai lintas mapel kelasnya, isi catatan dan ajukan rapor. Menulis nilai, presensi dan membuka kunci soal tetap memerlukan tugas mapel. |
| Kepala | Tinjau rapor yang diajukan atau disahkan, minta revisi atau sahkan per kelas. Tanpa perubahan data pengajaran. |
| Pengajar tanpa tugas, akun nonaktif dan pengunjung | Tidak dapat membaca data murid. |

Cetak hanya dari lembar satu murid setelah pengesahan internal. Cetakan mengandung data pribadi. Gunakan perangkat dan tujuan cetak tepercaya. Salinan cetak lama tidak dapat ditarik kembali lewat aplikasi. Keluar dari sesi setelah bekerja.

## Asumsi untuk peninjauan

- Semester ganjil Juli–Desember, genap Januari–Juni tahun berikutnya. Maksimum 150 entri murid termasuk arsip dan 60 mapel per kelas.
- Nilai dan bobot berupa bilangan bulat 0–100. Nilai akhir per mapel = jumlah hasil kali nilai dan bobot dibagi jumlah bobot positif, dibulatkan ke bilangan bulat terdekat (setengah ke atas). Bobot nol mengecualikan latihan. Nilai nol tetap sah, isian kosong belum dinilai.
- Pengajuan perlu kelas berisi murid aktif, sedikitnya satu asesmen berbobot di tiap mapel dan seluruh nilai berbobot lengkap. Kelengkapan presensi dan catatan diperiksa manusia.
- Hak akses menggunakan akun Ruang tim dan revisi akun saat penugasan. Penugasan tidak disimpulkan dari jadwal publik atau akun portal lama.

## Operasi dan privasi

- Aplikasi Leptos menerima data melalui `POST /kurikulum/api/akademik` dengan sesi `ruang_icn` dalam `Path=/kurikulum`, pemeriksaan asal, `X-Ruang` dan token CSRF. Nomor kelas dapat berada di alamat halaman. Data murid dan kunci soal tidak masuk alamat, berkas statis, papan kegiatan atau repositori.
- Perubahan memakai versi kelas dan transaksi. Konflik versi menghasilkan 409. Muat ulang sebelum mengulang perubahan. Penugasan diperiksa pada setiap permintaan. Halaman yang sedang terbuka memeriksa ulang secara berkala dan menutup tampilan saat kehilangan akses. Pencabutan tidak menghapus salinan yang sudah dilihat.
- [Skema tambahan](../shared/akademik/schema.sql) dibuat otomatis melalui inisialisasi SQLite Axum dan Durable Object `TIM` kelas `RuangTim` di Worker Rust. Tabel `ak_kelas`, `ak_baris` dan `ak_jejak` terpisah dari papan tim. Pengelola dapat melihat 30 tindakan terakhir beserta waktu, versi dan ID pelaku. Jejak ini bukan salinan nilai lama.
- Pertahankan identitas objek, migrasi, binding dan secret yang ada. Modul ini tidak memerlukan D1, R2 tambahan atau secret baru. Jangan menaruh data kelas di R2, `content/`, log isi permintaan atau file publik. Ikuti [panduan Worker](CLOUDFLARE.md) untuk layanan lain.
- Sebelum rilis, pastikan salinan pemulihan privat atau titik pemulihan tersedia. Uji kapasitas dengan volume fiktif setara satu semester. Saat rollback, pulihkan versi kode dan aset Worker Rust yang serasi. Pertahankan tabel baru dan jangan pulihkan seluruh objek bersama tanpa menilai dampaknya pada data lain.

## Verifikasi sebelum rilis

Jalankan pemeriksaan di `AGENTS.md` dan [panduan Worker](CLOUDFLARE.md). Uji khusus dapat dijalankan dengan `cargo test --locked -p ruang-kurikulum uji_akademik`. Di lingkungan terisolasi, uji sesi anonim, CSRF salah, guru tanpa tugas, beda kelas dan mapel, wali tanpa kunci soal, arsip, pencabutan, sunting serentak, nilai kosong, pengajuan, revisi dan pengesahan. Pastikan hasil cetak hanya satu murid terpilih dan halaman tanpa izin tidak memuat data. Periksa login lama secara terpisah tanpa mengubahnya.

Direktori otomatis memakai rute jadwal dan matriks Rust bila tersedia. Jika menggabungkan cabang jadwal, lewati patch direktori lama yang masih mengembalikan presensi ke portal asal.
