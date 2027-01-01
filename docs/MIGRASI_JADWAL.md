# Jadwal dan matriks guru kelas X

Tahap ini memindahkan tampilan umum jadwal mengajar 2026/2027 ke Leptos dan WebAssembly. Tautan layanan tim memakai pemeriksaan sesi dan izin yang sudah ada di Ruang tim. Rute portal lama, cookie, server, database dan berkas `content/` tetap seperti semula.

| Halaman | Cara memeriksa |
| --- | --- |
| `/kurikulum/jadwal/?hari=senin&kelas=X-1` | Pilih kelas dan hari. Buka JP 2 untuk melihat pengampu, jurnal, izin, dan simulasi tukar jam. |
| `/kurikulum/jadwal/?kelas=X-2&tampilan=pekan` | Periksa 50 JP mata pelajaran dan 1 JP bersama. Pilih satu JP untuk kembali ke rincian harian. |
| `/kurikulum/matriks/` | Cari kode, mata pelajaran atau tugas, saring hari dan kelas, urutkan berdasarkan JP. Pilih jam pada salah satu baris untuk melihat jam tersebut di jadwal. |
| `/kurikulum/matriks/?guru=piket&hari=Senin` | Enam pengampu bertugas, termasuk empat wakamad dengan tugas harian. Tugas piket tidak menambah JP. |
| `/kurikulum/asrama/` | Periksa kelompok Senin–Kamis, Jumat dan Sabtu. Jam kegiatan asrama tidak menggantikan waktu KBM. |
| `/kurikulum/klinik/` | Pilih kelas dan mapel. Periksa kedua isian di formulir setelah masuk dengan akun tim. |

## Sumber dan batas pemakaian

Rujukan adalah [jadwal portal madrasah](https://curriculum.irsyads.com/jadwal.html) dan data publik yang dirujuk halaman tersebut, versi `ea5e3d1885b7`. Salinan terbatas di `src/jadwal/pekan.json` memuat jam kelas, penugasan per mapel dan rutinitas. Jadwal reguler mengikuti `jadwal_kbm_v2`, sedangkan kegiatan asrama mengikuti `jadwal_harian`. Jam klinik menggunakan daftar khusus klinik. Hari Senin tertulis pukul 20.00 pada blok kelas dan 20.30 pada daftar klinik. Keduanya ditampilkan sampai madrasah memastikan waktu.

Kode G01–G21 berasal dari nomor urut matriks. Beberapa kode lama dipakai lebih dari sekali. Kode baru hanya dipakai untuk tampilan, tanpa pemetaan ke identitas atau akun. Filter memilih pengampu, dan total JP tetap menghitung beban mingguan mereka untuk semua kelas. Jam bersebelahan digabungkan per pengampu dan kelas selama tidak ada jeda. Salat Jumat dan istirahat tidak dihitung sebagai JP.

Perubahan jadwal memerlukan peninjauan ulang data dan rilis baru. Jangan memasukkan salinan data sumber utuh ke repositori. Saat memperbarui jadwal, periksa ulang setiap kombinasi hari, kelas, nomor JP, dan mapel terhadap matriks sumber. Jalankan tes untuk memastikan urutan jam, durasi, beban tiap pengampu serta jumlah kelas tetap benar.

Simulasi tukar jam memeriksa dua pengampu pada kelas yang sama dan durasi yang sama. Satu pilihan tidak boleh menyeberangi jeda atau ganti mapel. Tanggal, izin, piket, dan ketersediaan aktual tetap harus ditinjau. Simulasi hanya menyiapkan isian. Pemohon memilih akun rekan, lalu mengikuti proses persetujuan yang berlaku.

Riwayat jurnal, piket, klinik, dan izin menyaring jawaban server Ruang tim untuk akun aktif. Belum ada impor catatan lama, presensi individu atau perubahan hak akses. Lihat [peta migrasi](PETA_SITUS_TAYANG.md).

## Integrasi setelah PR #7 dan #4

Cabang ini berangkat dari `main` pada `e789917`. Menu dan kartu beranda langsung membuka rute Rust. Berkas `src/layanan.rs` untuk pencarian layanan baru diperkenalkan PR #7. Setelah PR #7 dan #4 masuk, perbarui cabang jadwal dari `main` dan terapkan perubahan direktori hanya pada cabang jadwal.

1. Periksa `git apply --check docs/Direktori-setelah-PR7.patch`, lalu jalankan `git apply docs/Direktori-setelah-PR7.patch` jika cocok. Jika direktori sudah berubah, cocokkan dengan langkah berikut.
2. Arahkan pintasan Jadwal dan entri jadwal serta matriks ke `Halaman::Jadwal.jalur()` dan `Halaman::Matriks.jalur()`. Tambahkan rutinitas asrama serta jadwal klinik. Pertahankan akses ke riwayat klinik lama dan halaman akun yang belum dipindahkan.
3. Jalankan `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked`, `trunk build --release`, dan `cargo run --locked --bin kemas -- dist <folder-baru>`. Uji pencarian layanan, tampilan ponsel, cetak A4 mendatar, dan akses tanpa sesi. Tinjau perubahan melalui PR sebelum pemasangan.
