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

fn publik(nama: &Path) -> bool {
    let Some(n) = nama.to_str() else { return false };
    let ekstensi = nama
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or_default();
    let folder = nama.parent().unwrap_or(Path::new(""));
    match ekstensi {
        "html" => n == "index.html",
        "wasm" | "js" => n.starts_with("irsyads-curriculum-") && nama.components().count() == 1,
        "css" => nama.components().count() == 1,
        "json" => nama.starts_with("content"),
        "ttf" => folder == Path::new("fonts"),
        "txt" => folder == Path::new("fonts") && n.ends_with("-OFL.txt"),
        "svg" => nama.starts_with("seni") || n.starts_with("curriculum-"),
        "png" | "webp" => nama.starts_with("seni"),
        _ => false,
    }
}

fn periksa(root: &Path, folder: &Path) -> Result<(), Box<dyn Error>> {
    for isi in fs::read_dir(folder)? {
        let isi = isi?;
        if isi.file_name().to_string_lossy().starts_with('.') {
            continue;
        }
        let jenis = isi.file_type()?;
        let path = isi.path();
        let rel = path.strip_prefix(root)?;
        if jenis.is_dir()
            && !isi.file_name().eq_ignore_ascii_case("private")
            && ["seni", "content", "fonts"]
                .iter()
                .any(|p| rel.starts_with(p))
        {
            periksa(root, &path)?;
        } else if !jenis.is_file() || !publik(rel) {
            return Err(
                "Paket mengandung berkas privat, tautan, atau jenis aset di luar daftar publik."
                    .into(),
            );
        }
    }
    Ok(())
}

/// Gambar latar kecil yang terlihat pertama, supaya tidak menunggu WASM.
fn pramuat(h: &Halaman) -> &'static str {
    match h {
        Halaman::Beranda => {
            r#"<link rel="preload" href="/kurikulum/seni/fajar.svg" as="image"><link rel="preload" href="/kurikulum/seni/butir.svg" as="image">"#
        }
        Halaman::Pustaka => {
            r#"<link rel="preload" href="/kurikulum/seni/pustaka/pola.svg" as="image"><link rel="preload" href="/kurikulum/seni/butir.svg" as="image">"#
        }
        _ => "",
    }
}

// Navigasi memakai dokumen HTML baru per rute. CSS yang tidak dipakai
// pada rute tersebut tidak perlu memblokir penampilan pertama.
fn gaya(html: &str, halaman: &Halaman) -> String {
    let khusus = [
        ("kalender", *halaman == Halaman::Kalender),
        ("pustaka", *halaman == Halaman::Pustaka),
        (
            "guru",
            matches!(halaman, Halaman::Jurnal | Halaman::BukuKerja),
        ),
        ("ttd", matches!(halaman, Halaman::Ttd | Halaman::Cek)),
    ];
    html.split_inclusive('>')
        .filter(|tag| {
            !tag.trim_start().starts_with("<link rel=\"stylesheet\"")
                || khusus.iter().all(|(nama, dipakai)| {
                    *dipakai || !tag.contains(&format!("href=\"/kurikulum/{nama}-"))
                })
        })
        .collect()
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
    periksa(dari, dari)?;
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
        let kepala = if matches!(h, Halaman::Sunting | Halaman::Ttd | Halaman::Cek) {
            kepala + NOINDEX
        } else {
            kepala
        };
        let mut halaman = gaya(&kerangka, h).replace(&judul, &(kepala + pramuat(h)));
        if matches!(h, Halaman::Jurnal | Halaman::BukuKerja) {
            halaman = halaman.replacen("</head>", &format!("{NOINDEX}</head>"), 1);
        }
        if *h == Halaman::Kalender {
            halaman = halaman.replacen(
                "</head>",
                r#"<link rel="icon" type="image/png" href="/kurikulum/seni/icn.png"></head>"#,
                1,
            );
        }
        fs::write(tempat.join("index.html"), halaman)?;
    }
    let hilang = format!(
        "<title>{}</title><meta name=\"robots\" content=\"noindex\">",
        Halaman::TidakAda.judul()
    );
    fs::write(
        modul.join("404.html"),
        gaya(&kerangka, &Halaman::TidakAda).replace(&judul, &hilang),
    )?;
    fs::write(ke.join("_headers"), KEPALA)?;
    println!("{} halaman siap di {}", halaman.len(), ke.display());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saring_paket() {
        for nama in [
            "buku.pdf",
            "seni/buku.PDF",
            "seni/arsip.zip",
            "data.json",
            "config.toml",
            "catatan.txt",
            "rahasia.docx",
        ] {
            assert!(!publik(Path::new(nama)));
        }
        for nama in ["content/sop.json", "fonts/Amiri-OFL.txt", "seni/icn.png"] {
            assert!(publik(Path::new(nama)));
        }
        let root = env::temp_dir().join(format!("kemas-{}", std::process::id()));
        fs::create_dir(&root).unwrap();
        let folder = root.join("seni/Private");
        fs::create_dir_all(&folder).unwrap();
        assert!(periksa(&root, &root).is_err());
        fs::remove_dir(&folder).unwrap();
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink(&root, root.join("seni/link.svg")).unwrap();
            assert!(periksa(&root, &root).is_err());
        }
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn css_per_halaman() {
        let html = r#"<head><link rel="stylesheet" href="/kurikulum/style-a.css"><link rel="stylesheet" href="/kurikulum/pustaka-b.css"><link rel="stylesheet" href="/kurikulum/kalender-c.css"><link rel="stylesheet" href="/kurikulum/ttd-d.css"></head>"#;
        assert!(!gaya(html, &Halaman::Beranda).contains("kalender-"));
        assert!(!gaya(html, &Halaman::Kalender).contains("pustaka-"));
        assert!(gaya(html, &Halaman::Kalender).contains("kalender-"));
        assert!(gaya(html, &Halaman::Pustaka).contains("pustaka-"));
        assert!(!gaya(html, &Halaman::Pustaka).contains("ttd-"));
        assert!(gaya(html, &Halaman::Cek).contains("ttd-"));
        assert!(gaya(html, &Halaman::Ttd).contains("ttd-"));
        assert!(gaya(html, &Halaman::Tim).contains("style-"));
    }
}
