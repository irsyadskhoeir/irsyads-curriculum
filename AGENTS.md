# Aturan kerja untuk AI

Repo ini publik. Baca berkas ini, lalu README, sebelum mengubah apa pun.

1. **Semuanya Rust.** Tampilan memakai Leptos dan WebAssembly, alat bantu juga Rust. Jangan menambah kerangka JavaScript atau TypeScript. HTML dan CSS dipakai seperlunya.
2. **Tidak ada data pribadi.** Jangan memasukkan nama murid, guru, atau pejabat (tulis jabatannya), NIP, NISN, nomor telepon, alamat email, nilai, presensi, atau foto orang.
3. **Tidak ada rahasia.** Kunci, token, kata sandi, dan `.env` tidak masuk repo.
4. **Jangan mengarang isi.** Tanggal kalender dan isi SOP hanya dari dokumen yang diberikan pemilik. Bila belum ada, biarkan `belum-ada`.
5. **Bedakan usulan dan yang sudah disahkan.** `disahkan` hanya dipakai bila pemilik menyatakannya.
6. **Jalur `/kurikulum/`** ditetapkan di `src/lib.rs` dan `Trunk.toml`; keduanya harus sama.
7. **Kerjakan di cabang sendiri** dan ajukan pull request ke `main`. Pemasangan ke alamat asli diputuskan pemilik. Perubahan `content/` di `main` langsung tayang, jadi jangan menulis langsung ke `main`.
8. Bahasa situs adalah bahasa Indonesia baku yang mudah dibaca. Tampilan harus nyaman di HP (390 px), bisa dipakai dengan keyboard, dan terbaca pada tema terang maupun gelap.

Sebelum mengajukan perubahan:

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test --locked
trunk build --release
```
