# Irsyads Curriculum

Sumber baru `curriculum.irsyads.com` dengan Rust, Leptos, dan WebAssembly. Modul ini dipasang di jalur `/kurikulum/`.

**Status:** kalender dan buku SOP tayang di <https://curriculum.irsyads.com/kurikulum/> sebagai usulan. Halaman lain di `curriculum.irsyads.com` masih versi lama (HTML dan JavaScript).

Mulai dari [AGENTS.md](AGENTS.md) untuk aturan kerja dan [docs/PETA_SITUS_TAYANG.md](docs/PETA_SITUS_TAYANG.md) untuk halaman yang perlu dibangun ulang.

## Susunan

| Berkas | Isi |
| --- | --- |
| `content/kalender.json` | Kalender akademik |
| `content/sop.json` | Daftar isi buku SOP |
| `content/sop/<kode>.json` | Isi satu SOP atau ketentuan |
| `src/data.rs` | Bentuk data dan tes isinya |
| `src/muat.rs` | Mengambil isi terbaru dari GitHub |
| `src/sunting.rs` | Halaman sunting |
| `src/halaman.rs` | Tampilan setiap halaman |
| `src/lib.rs` | Alamat halaman, kepala, dan kaki situs |
| `src/tema.rs` | Tema terang dan gelap |
| `src/bin/kemas.rs` | Pengemas hasil build |
| `style.css` | Gaya; warna dan huruf dasarnya dari `assets/tokens.css` |

## Mengubah isi

Cara termudah: buka <https://curriculum.irsyads.com/kurikulum/sunting/>, ubah isinya, pilih **Salin isi berkas**, lalu tempel ke berkas yang sama di GitHub dan simpan. Draf hanya ada di browser penyunting. Yang bisa menyimpan hanya akun dengan akses tulis ke repo ini.

**Perubahan `content/` di cabang `main` langsung tayang** dalam sekitar lima menit tanpa memasang ulang situs. Berkas yang tidak lolos pemeriksaan diabaikan, dan situs menampilkan salinan dari rilis terakhir.

- `status`: `belum-ada`, `usulan`, atau `disahkan`.
- `jenis` kegiatan: `belajar`, `penilaian`, `libur`, atau `kegiatan`.
- `kepastian` kegiatan: `tetap`, `rencana`, `konfirmasi`, `portal`, atau `lewat`.
- Kegiatan diurutkan menurut tanggal mulai.
- `kode` SOP menjadi alamat dan nama berkas, misalnya `sop-kur-06` untuk `/kurikulum/sop/sop-kur-06/`.
- Untuk SOP baru, simpan `content/sop/<kode>.json` dulu, lalu tambahkan ke `content/sop.json`.
- SOP baru langsung bisa dibuka. Alamatnya baru punya halaman sendiri untuk mesin pencari setelah rilis berikutnya.

## Menjalankan

Perlu Rust dengan target `wasm32-unknown-unknown` dan [Trunk](https://trunkrs.dev).

```sh
cargo test --locked
trunk serve                      # http://127.0.0.1:4590/kurikulum/
trunk build --release
cargo run --bin kemas -- dist rilis
```

`rilis` harus folder baru. Hasilnya berkas statis dengan satu berkas HTML untuk setiap alamat.

## Lisensi

Huruf Plus Jakarta Sans dan Playfair Display memakai SIL Open Font License; teksnya ada di `assets/fonts`. Kode dan isi lain belum diberi lisensi.
