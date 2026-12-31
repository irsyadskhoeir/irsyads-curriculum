# Irsyads Curriculum

Sumber baru `curriculum.irsyads.com` dengan Rust, Leptos, dan WebAssembly. Modul ini dipasang di jalur `/kurikulum/`.

**Status:** fondasi. Situs yang tayang sekarang masih versi lama (HTML dan JavaScript). Repo ini belum terpasang di alamat asli.

Mulai dari [AGENTS.md](AGENTS.md) untuk aturan kerja dan [docs/PETA_SITUS_TAYANG.md](docs/PETA_SITUS_TAYANG.md) untuk halaman yang perlu dibangun ulang.

## Susunan

| Berkas | Isi |
| --- | --- |
| `content/kalender.json` | Kalender akademik |
| `content/sop.json` | Buku SOP |
| `src/data.rs` | Bentuk data dan tes isinya |
| `src/halaman.rs` | Tampilan setiap halaman |
| `src/lib.rs` | Alamat halaman, kepala, dan kaki situs |
| `src/tema.rs` | Tema terang dan gelap |
| `src/bin/kemas.rs` | Pengemas hasil build |
| `style.css` | Gaya; warna dan huruf dasarnya dari `assets/tokens.css` |

## Mengisi kalender

```json
{
  "tahun": "2026/2027",
  "status": "usulan",
  "versi": "contoh",
  "sumber": "nama dokumen sumber",
  "kegiatan": [
    { "mulai": "2026-07-13", "selesai": "2026-07-17", "judul": "Contoh kegiatan", "jenis": "kegiatan", "catatan": "" }
  ]
}
```

- `status`: `belum-ada`, `usulan`, atau `disahkan`.
- `jenis`: `belajar`, `penilaian`, `libur`, atau `kegiatan`.
- Urutkan menurut tanggal mulai.

## Mengisi buku SOP

```json
{
  "judul": "Buku SOP Bidang Kurikulum",
  "status": "usulan",
  "versi": "contoh",
  "dokumen": [
    {
      "kode": "contoh-prosedur",
      "judul": "Contoh prosedur",
      "status": "usulan",
      "ringkasan": "Satu kalimat tentang kegunaannya.",
      "bagian": [{ "judul": "Langkah", "isi": ["Langkah pertama", "Langkah kedua"] }]
    }
  ]
}
```

`kode` menjadi alamat, misalnya `/kurikulum/sop/contoh-prosedur/`.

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
