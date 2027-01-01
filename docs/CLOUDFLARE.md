# Serah terima Worker Rust untuk pengelola

Pemasangan dilakukan oleh pemilik melalui Claude dengan konfigurasi yang ada di komputer pemilik. Contoh ini untuk ditinjau di PR. Tidak ada perintah pemasangan otomatis.

## Batas perubahan

| Komponen | Keputusan |
| --- | --- |
| Worker tujuan | `irsyadskhoeir-curriculum-rust` saja |
| Rute | `curriculum.irsyads.com/kurikulum` dan `curriculum.irsyads.com/kurikulum/*` |
| Worker lama | Pertahankan `irsyadskhoeir-curriculum-continuity` beserta domain, login, rute, cookie, secret, dan penyimpanannya |
| API | Semua permintaan tim, termasuk media internal, berada di bawah `/kurikulum/api/` |
| Sesi | Cookie host-only `ruang_icn` dengan `Path=/kurikulum`, `Secure`, `HttpOnly`, dan `SameSite=Lax` |
| Konten | Pertahankan `content/`, `src/muat.rs`, `src/sunting.rs` dan jalur `/kurikulum/sunting/` |

Modul memakai akun sendiri. Worker tidak membaca nilai cookie lama dan tidak menghubungi layanan login lama. SSO belum aktif. Penyatuan identitas kelak memerlukan mekanisme resmi untuk memverifikasi identitas dan penugasan staf, tanpa menyalin cookie atau menerima peran dari peramban. Jangan meneruskan semua header cookie ke layanan lain.

## Konfigurasi dan basis data

Gunakan [contoh Wrangler](../edge/wrangler.example.toml) untuk membandingkan konfigurasi lokal pemilik. Pertahankan ID akun, zona dan riwayat migrasi yang benar. Jalur pada contoh relatif terhadap direktori `edge/`. Bindings ini hanya milik Worker Rust.

| Nama | Jenis dan fungsi |
| --- | --- |
| `ASSETS` | Hasil `kemas` di `rilis/`. Pertahankan subdirektori `kurikulum`, `run_worker_first` dan pengaturan HTML dalam contoh |
| `TIM` | Durable Object kelas Rust `RuangTim` dengan penyimpanan SQLite. Seluruh tim menggunakan satu objek bernama `kurikulum-ma-icn` |
| `BAHAN` | Bucket R2 khusus dengan akses publik dimatikan. Ganti penanda nama bucket di contoh sesuai lingkungan |

[Skema SQL](../edge/schema.sql) dimuat langsung dari Rust. Migrasi awal membuat kelas SQLite melalui `new_sqlite_classes`. Gunakan tag migrasi yang belum dipakai pada Worker tujuan. Pertahankan kelas dan nama objek saat memperbarui versi untuk menjaga data. Tabel berisi akun, sesi, pembatasan percobaan masuk, catatan, riwayat, dan penanda impor. Informasi perubahan program dan evaluasi disimpan dalam transaksi. Skema Axum lokal berbeda. Jangan mengunggah basis data lokal ke R2.

### Nama secret

| Nama | Pemakaian |
| --- | --- |
| `KURIKULUM_ADMIN_AWAL` | Satu-satunya secret aplikasi untuk menyiapkan akun administrator awal pada basis data kosong |

Buat nilai acak kuat sepanjang 32–256 byte yang dapat diketik, di pengelola sandi. Masukkan lewat pengelola secret Cloudflare khusus Worker baru. Hindari penyimpanan di Git, konfigurasi Wrangler, riwayat terminal, dan log. Saat permintaan login pertama diterima, server membuat hash Argon2id. Masuk menggunakan akun `admin` dan ganti sandi dalam sesi awal 15 menit. Sandi sementara berlaku tujuh hari sejak akun dibuat. Sesudah sandi diganti dan login diuji ulang, hapus secret awal dari Worker. Mengatur ulang secret tidak mereset akun yang sudah ada. Tambahkan administrator pemulihan yang berwenang.

## Bahan terpisah

| Kunci objek R2 | Akses |
| --- | --- |
| `publik/profil.json` | Dipublikasikan melalui `/kurikulum/profil.json`. Berisi bidang teks `nama`, `gelar`, `ringkas`, `pendidikan`, `fokus` |
| `publik/potret.webp` | Potret resmi melalui `/kurikulum/potret.webp`. Gunakan hanya berkas yang disetujui untuk publikasi |
| `seed.json` | Bahan program, kebutuhan dan agenda awal dari paket internal. Hanya dibaca server |
| `media/` | Materi raker, SOP internal dan formulir untuk staf setelah masuk dan mengganti sandi. Buku yang masih tersimpan di sini tidak dilayani; lihat [Pustaka privat](PUSTAKA_PRIVAT.md) |

Siapkan bahan awal sebelum membuka ruang tim untuk pertama kali. Saat catatan tim diakses pertama kali, impor dilakukan satu kali. Tanpa `seed.json`, ruang tim menjawab 503 dan penanda impor tidak disimpan, jadi bahan dapat diunggah lalu halaman dibuka lagi. Untuk mulai tanpa data awal, unggah berkas dengan daftar `program`, `agenda`, dan `need` yang kosong. Unggahan berikutnya tidak menimpa catatan. Jika profil tidak tersedia, antarmuka menggunakan jabatan dan lambang ICN. Jangan memasukkan paket internal, foto, nama orang, materi siswa, sandi atau direktori privat ke Git atau `ASSETS`.

## Pemeriksaan lokal

Gunakan Rust stabil, target WebAssembly, Trunk dan worker-build. Jalankan dari akar repositori dengan direktori keluaran baru.

```sh
rustup target add wasm32-unknown-unknown
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
trunk build --release
cargo run --locked --bin kemas -- dist rilis
cd edge
cargo fmt --check
cargo clippy --locked --target wasm32-unknown-unknown -- -D warnings
worker-build --release --no-opt
```

Versi pengujian menggunakan Trunk 0.22.3, worker-build 0.10.0 dan Wrangler 4.177.0. Samakan versi wasm-bindgen CLI dengan lockfile masing-masing proyek. Gunakan `WASM_BINDGEN_BIN` jika versi untuk Worker berbeda. Kode JavaScript di keluaran build merupakan pemuat hasil kompiler.

Untuk simulasi, salin contoh ke `edge/wrangler.local.toml`, hilangkan rute produksi, gunakan bucket uji, secret uji di `edge/.dev.vars` dan data fiktif. Jalankan `wrangler dev --local -c wrangler.local.toml` dari `edge/`. Jangan gunakan binding jarak jauh. Periksa batas CPU untuk hashing Argon2id, kuota Durable Objects dan ukuran aset sebelum pemilik memutuskan rilis.

1. Periksa pengalihan jalur tanpa garis miring, kalender, editor, pencarian, dokumen `sop-kur-07`, ketentuan `a-01`, serta tampilan terang dan gelap pada lebar 390 piksel. CSP harus mengizinkan pembacaan konten dari `raw.githubusercontent.com`.
2. Tanpa sesi, pastikan `/kurikulum/api/session` mengembalikan objek kosong dan akses ke `/kurikulum/api/board` serta `/kurikulum/api/media/sop.json` menghasilkan 401. `/kurikulum/api/media/buku.pdf` harus menghasilkan 404, dengan maupun tanpa sesi. Jalur di luar modul tidak dilayani Worker ini.
3. Uji penggantian sandi, hak lima peran, komentar, perubahan bersamaan, persetujuan, penonaktifan akun dan logout. Verifikasi cookie beserta jalurnya. Pastikan sesi web lama tetap berfungsi secara terpisah.
4. Sebelum perubahan produksi, catat versi Worker statis, rute yang berlaku, status migrasi dan opsi pemulihan SQLite. Jika perlu kembali, pulihkan versi statis Worker baru yang kompatibel dengan binding yang sudah dibuat. Jika migrasi mencegah pemulihan versi, gunakan kembali aset statis lama sambil mempertahankan kelas penyimpanan. Jangan menghapus namespace, objek, atau bucket.

Setiap perubahan isi di `main` dapat langsung tampil sesudah cache GitHub diperbarui. Selalu periksa perubahan di cabang dan ajukan PR sebelum digabungkan.
