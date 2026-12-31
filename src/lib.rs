//! Irsyads Curriculum. Modul ini dipasang di jalur `/kurikulum/`.
pub mod data;
mod halaman;
mod tema;

use leptos::prelude::*;

/// Jalur tempat modul dipasang. Samakan dengan `public_url` di `Trunk.toml`.
pub const DASAR: &str = "/kurikulum";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Halaman {
    Beranda,
    Kalender,
    Sop,
    Dokumen(String),
    TidakAda,
}

impl Halaman {
    #[must_use]
    pub fn dari(jalur: &str) -> Self {
        let Some(sisa) = jalur.strip_prefix(DASAR) else {
            return Self::TidakAda;
        };
        if !sisa.is_empty() && !sisa.starts_with('/') {
            return Self::TidakAda;
        }
        let bagian: Vec<&str> = sisa.trim_matches('/').split('/').collect();
        match bagian[..] {
            [""] => Self::Beranda,
            ["kalender"] => Self::Kalender,
            ["sop"] => Self::Sop,
            ["sop", kode] if data::sop().dokumen.iter().any(|d| d.kode == kode) => {
                Self::Dokumen(kode.into())
            }
            _ => Self::TidakAda,
        }
    }

    #[must_use]
    pub fn jalur(&self) -> String {
        match self {
            Self::Beranda | Self::TidakAda => format!("{DASAR}/"),
            Self::Kalender => format!("{DASAR}/kalender/"),
            Self::Sop => format!("{DASAR}/sop/"),
            Self::Dokumen(kode) => format!("{DASAR}/sop/{kode}/"),
        }
    }

    #[must_use]
    pub fn judul(&self) -> String {
        match self {
            Self::Beranda => "Irsyads Curriculum".into(),
            Self::Kalender => "Kalender akademik, Irsyads Curriculum".into(),
            Self::Sop => "Buku SOP, Irsyads Curriculum".into(),
            Self::Dokumen(kode) => {
                let nama = data::sop()
                    .dokumen
                    .into_iter()
                    .find(|d| d.kode == *kode)
                    .map(|d| d.judul);
                format!("{}, Irsyads Curriculum", nama.unwrap_or_default())
            }
            Self::TidakAda => "Halaman tidak ada, Irsyads Curriculum".into(),
        }
    }

    /// Semua halaman yang punya alamat sendiri.
    #[must_use]
    pub fn semua() -> Vec<Self> {
        let mut daftar = vec![Self::Beranda, Self::Kalender, Self::Sop];
        daftar.extend(
            data::sop()
                .dokumen
                .into_iter()
                .map(|d| Self::Dokumen(d.kode)),
        );
        daftar
    }
}

#[component]
fn App() -> impl IntoView {
    let halaman = Halaman::dari(&window().location().pathname().unwrap_or_default());
    document().set_title(&halaman.judul());
    let kini = |tujuan: &Halaman| match (&halaman, tujuan) {
        (Halaman::Dokumen(_), Halaman::Sop) => Some("true"),
        (a, b) if a == b => Some("page"),
        _ => None,
    };
    let menu = [(Halaman::Kalender, "Kalender"), (Halaman::Sop, "Buku SOP")]
        .map(|(h, nama)| view! { <a href=h.jalur() aria-current=kini(&h)>{nama}</a> })
        .collect_view();
    view! {
        <a class="lewati" href="#isi">"Lewati ke konten"</a>
        <header class="kepala"><div>
            <a class="merek" href=Halaman::Beranda.jalur()>"irsyads "<span>"Curriculum"</span></a>
            <nav aria-label="Bagian Curriculum">{menu}</nav>
            <tema::Tombol/>
        </div></header>
        <main id="isi" tabindex="-1">{halaman::tampil(&halaman)}</main>
        <footer><p><a href="https://irsyads.com/id">"irsyads.com"</a>
            <a href="https://academy.irsyads.com">"Academy"</a>
            <a href="https://irsyads.com/id/privacy">"Privasi"</a></p></footer>
    }
}

/// Memasang aplikasi ke halaman.
pub fn mulai() {
    mount_to_body(App);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn alamat_bolak_balik_sama() {
        for h in Halaman::semua() {
            assert_eq!(Halaman::dari(&h.jalur()), h);
            assert_eq!(Halaman::dari(h.jalur().trim_end_matches('/')), h);
        }
    }

    #[test]
    fn alamat_asing_tidak_dianggap_ada() {
        for jalur in [
            "/",
            "/kurikulumx",
            "/kurikulum/lain",
            "/kurikulum/sop/tidak-ada",
            "/kurikulum/kalender/x",
        ] {
            assert_eq!(Halaman::dari(jalur), Halaman::TidakAda, "{jalur}");
        }
    }

    #[test]
    fn jalur_sama_dengan_trunk() {
        assert!(include_str!("../Trunk.toml").contains(&format!("public_url = \"{DASAR}/\"")));
    }
}
