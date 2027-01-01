//! Mengubah hasil `trunk build` menjadi berkas statis siap pasang.
//! Setiap alamat mendapat berkasnya sendiri, jadi alamat asing dijawab 404.
//! Pakai: `cargo run --bin kemas -- <hasil trunk> <folder baru>`
use std::{env, error::Error, fs, path::Path};

use irsyads_curriculum::{Halaman, DASAR};

const NOINDEX: &str = "<meta name=\"robots\" content=\"noindex\">";

const KEPALA: &str = "/kurikulum/*
  X-Content-Type-Options: nosniff
  X-Frame-Options: DENY
  Referrer-Policy: strict-origin-when-cross-origin
  Permissions-Policy: camera=(), microphone=(), geolocation=()
  Content-Security-Policy: default-src 'self'; script-src 'self' 'unsafe-inline' 'wasm-unsafe-eval'; style-src 'self' 'unsafe-inline'; img-src 'self' data:; object-src 'none'; base-uri 'none'; frame-ancestors 'none'; form-action 'self'; connect-src 'self' https://raw.githubusercontent.com
";

fn aman(teks: &str) -> String {
    teks.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

fn salin(dari: &Path, ke: &Path) -> Result<(), Box<dyn Error>> {
    fs::create_dir_all(ke)?;
    for isi in fs::read_dir(dari)? {
        let isi = isi?;
        // Berkas kunci milik Trunk tidak ikut rilis.
        if isi.file_name().to_string_lossy().starts_with('.') {
            continue;
        }
        let tujuan = ke.join(isi.file_name());
        if isi.file_type()?.is_dir() {
            salin(&isi.path(), &tujuan)?;
        } else {
            fs::copy(isi.path(), tujuan)?;
        }
    }
    Ok(())
}

fn main() -> Result<(), Box<dyn Error>> {
    let argumen: Vec<String> = env::args().skip(1).collect();
    let [dari, ke] = &argumen[..] else {
        return Err("Pakai: kemas <hasil trunk> <folder baru>".into());
    };
    let (dari, ke) = (Path::new(dari), Path::new(ke));
    if ke.exists() {
        return Err(format!("{} sudah ada; pakai folder baru", ke.display()).into());
    }
    let kerangka = fs::read_to_string(dari.join("index.html"))?;
    if kerangka.contains(".well-known/trunk/ws") {
        return Err("Ini hasil `trunk serve`; jalankan `trunk build --release`".into());
    }
    let judul = format!("<title>{}</title>", Halaman::Beranda.judul());
    if kerangka.matches(&judul).count() != 1 {
        return Err("Judul di index.html tidak cocok".into());
    }
    let modul = ke.join(DASAR.trim_start_matches('/'));
    salin(dari, &modul)?;
    let halaman = Halaman::semua();
    for h in &halaman {
        let tempat = ke.join(h.jalur().trim_start_matches('/'));
        fs::create_dir_all(&tempat)?;
        let kepala = format!(
            "<title>{}</title><link rel=\"canonical\" href=\"https://curriculum.irsyads.com{}\">",
            aman(&h.judul()),
            h.jalur()
        );
        let kepala = if *h == Halaman::Sunting {
            kepala + NOINDEX
        } else {
            kepala
        };
        let mut halaman = kerangka.replace(&judul, &kepala);
        if *h == Halaman::Kalender {
            halaman = halaman.replacen(
                "</head>",
                r#"<link rel="icon" type="image/png" href="/kurikulum/seni/icn.png"></head>"#,
                1,
            );
        }
        if !matches!(
            h,
            Halaman::Jadwal | Halaman::Matriks | Halaman::Asrama | Halaman::Klinik
        ) {
            halaman = halaman
                .split_inclusive('>')
                .filter(|tag| {
                    !tag.trim_start().starts_with("<link rel=\"stylesheet\"")
                        || !tag.contains("href=\"/kurikulum/jadwal-")
                })
                .collect();
        }
        fs::write(tempat.join("index.html"), halaman)?;
    }
    let hilang = format!(
        "<title>{}</title><meta name=\"robots\" content=\"noindex\">",
        Halaman::TidakAda.judul()
    );
    fs::write(modul.join("404.html"), kerangka.replace(&judul, &hilang))?;
    fs::write(ke.join("_headers"), KEPALA)?;
    println!("{} halaman siap di {}", halaman.len(), ke.display());
    Ok(())
}
