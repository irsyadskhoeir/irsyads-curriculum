//! Irsyads Curriculum. Modul ini dipasang di jalur `/kurikulum/`.
mod ajuan;
mod akademik;
mod api;
mod cari;
pub mod data;
mod halaman;
mod kalender;
mod layanan;
mod muat;
mod presentasi;
mod profil;
mod pustaka;
mod sunting;
mod tema;
mod tim;
mod ttd;
mod visual;

use leptos::prelude::*;

/// Jalur tempat modul dipasang. Samakan dengan `public_url` di `Trunk.toml`.
pub const DASAR: &str = "/kurikulum";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Halaman {
    Beranda,
    Kalender,
    Sunting,
    Pustaka,
    Tim,
    Ajuan,
    Ttd,
    Cek,
    Paparan,
    Wakakur,
    Sop,
    Akademik,
    Murid,
    Presensi,
    Asesmen,
    Rapor,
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
            ["sunting"] => Self::Sunting,
            ["kalender"] => Self::Kalender,
            ["pustaka"] => Self::Pustaka,
            ["tim"] => Self::Tim,
            ["ajuan"] => Self::Ajuan,
            ["ttd"] => Self::Ttd,
            ["cek"] => Self::Cek,
            ["paparan"] => Self::Paparan,
            ["wakakur"] => Self::Wakakur,
            ["sop"] => Self::Sop,
            ["akademik"] => Self::Akademik,
            ["murid"] => Self::Murid,
            ["presensi"] => Self::Presensi,
            ["asesmen"] => Self::Asesmen,
            ["rapor"] => Self::Rapor,
            ["sop", kode] if data::kode_sah(kode) => Self::Dokumen(kode.into()),
            _ => Self::TidakAda,
        }
    }

    #[must_use]
    pub fn jalur(&self) -> String {
        match self {
            Self::Beranda | Self::TidakAda => format!("{DASAR}/"),
            Self::Sunting => format!("{DASAR}/sunting/"),
            Self::Kalender => format!("{DASAR}/kalender/"),
            Self::Pustaka => format!("{DASAR}/pustaka/"),
            Self::Tim => format!("{DASAR}/tim/"),
            Self::Ajuan => format!("{DASAR}/ajuan/"),
            Self::Ttd => format!("{DASAR}/ttd/"),
            Self::Cek => format!("{DASAR}/cek/"),
            Self::Paparan => format!("{DASAR}/paparan/"),
            Self::Wakakur => format!("{DASAR}/wakakur/"),
            Self::Sop => format!("{DASAR}/sop/"),
            Self::Akademik => format!("{DASAR}/akademik/"),
            Self::Murid => format!("{DASAR}/murid/"),
            Self::Presensi => format!("{DASAR}/presensi/"),
            Self::Asesmen => format!("{DASAR}/asesmen/"),
            Self::Rapor => format!("{DASAR}/rapor/"),
            Self::Dokumen(kode) => format!("{DASAR}/sop/{kode}/"),
        }
    }

    #[must_use]
    pub fn judul(&self) -> String {
        match self {
            Self::Beranda => "Irsyads Curriculum".into(),
            Self::Sunting => "Sunting isi · Irsyads Curriculum".into(),
            Self::Kalender => "Kalender Akademik · MA Insan Cendekia Nusantara".into(),
            Self::Pustaka => "Pustaka · Irsyads Curriculum".into(),
            Self::Tim => "Ruang tim · Irsyads Curriculum".into(),
            Self::Ajuan => "Ajuan · Irsyads Curriculum".into(),
            Self::Ttd => "Tanda tangan · Irsyads Curriculum".into(),
            Self::Cek => "Periksa dokumen · Irsyads Curriculum".into(),
            Self::Paparan => "Raker · Irsyads Curriculum".into(),
            Self::Wakakur => "Profil Wakakur · Irsyads Curriculum".into(),
            Self::Sop => "Buku SOP, Irsyads Curriculum".into(),
            Self::Akademik => "Kelola kelas · MA ICN".into(),
            Self::Murid => "Data murid · MA ICN".into(),
            Self::Presensi => "Presensi · MA ICN".into(),
            Self::Asesmen => "Asesmen · MA ICN".into(),
            Self::Rapor => "Rapor dan leger · MA ICN".into(),
            Self::Dokumen(kode) => {
                let nama = data::sop()
                    .dokumen
                    .into_iter()
                    .find(|d| d.kode == *kode)
                    .map(|d| d.judul);
                format!(
                    "{}, Irsyads Curriculum",
                    nama.unwrap_or_else(|| "SOP".into())
                )
            }
            Self::TidakAda => "Halaman tidak ada, Irsyads Curriculum".into(),
        }
    }

    #[must_use]
    pub fn akademik(&self) -> bool {
        matches!(
            self,
            Self::Akademik | Self::Murid | Self::Presensi | Self::Asesmen | Self::Rapor
        )
    }
    /// Semua halaman yang punya alamat sendiri.
    #[must_use]
    pub fn semua() -> Vec<Self> {
        let mut daftar = vec![
            Self::Beranda,
            Self::Kalender,
            Self::Sunting,
            Self::Dokumen("r36a-47".into()),
            Self::Sop,
            Self::Akademik,
            Self::Murid,
            Self::Presensi,
            Self::Asesmen,
            Self::Rapor,
            Self::Pustaka,
            Self::Tim,
            Self::Ajuan,
            Self::Ttd,
            Self::Cek,
            Self::Paparan,
            Self::Wakakur,
        ];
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

    let layar = halaman == Halaman::Paparan;
    let kalender = halaman == Halaman::Kalender;
    let buka = RwSignal::new(false);
    let menu = [
        (Halaman::Beranda, "Beranda"),
        (Halaman::Kalender, "Kalender"),
        (Halaman::Sop, "Cari SOP"),
        (Halaman::Pustaka, "Pustaka"),
        (Halaman::Ajuan, "Ajuan"),
        (Halaman::Paparan, "Raker"),
        (Halaman::Wakakur, "Wakakur"),
    ]
    .map(|(h, nama)| {
        view! {
            <a href=h.jalur() aria-current=kini(&h)>
                {nama}
            </a>
        }
    })
    .collect_view();
    let sesi = api::sesi();
    provide_context(sesi);
    let profil = (!kalender).then(profil::data);
    if let Some(p) = profil {
        provide_context(p);
    }
    let isi = halaman::tampil(&halaman);
    view! {
        <a class="lewati" href="#isi">
            "Lewati ke konten"
        </a>
        <header class="kepala" hidden=layar>
            <div class="wrap">
                <a class="merek" href=Halaman::Beranda.jalur()>
                    <img class="lambang" src="/kurikulum/seni/icn.png" width="56" height="56" alt="MA ICN"/>
                    {if kalender {
                        view! {
                            <span class="kal-merek">"MA ICN"<b>"Purwakarta"</b></span>
                        }.into_any()
                    } else {
                        view! {
                            <img class="pena" src="/kurikulum/seni/pena.svg" width="16" height="45" alt=""/>
                            <span>"irsyads"<b>"Curriculum"</b></span>
                        }.into_any()
                    }}
                </a>
                <nav class:buka=move || buka.get() aria-label="Navigasi utama">
                    {menu}
                </nav>
                <tema::Tombol />
                <a class="btn tim" href=Halaman::Tim.jalur()>
                    {visual::ikon("user")}
                    {move || {
                        if sesi.with(|v| v["user"]["id"].is_number()) { "Ruang tim" } else { "Masuk tim" }
                    }}
                </a>
                <button
                    class="menu"
                    aria-label="Menu utama"
                    aria-expanded=move || buka.get().to_string()
                    on:click=move |_| buka.update(|x| *x = !*x)
                >
                    {move || visual::ikon(if buka.get() { "close" } else { "menu" })}
                </button>
            </div>
        </header>
        <main id="isi" tabindex="-1" class:wrap=!layar>
            {isi}
        </main>
        <footer class="wrap" hidden=layar>
            <div class="kredit">
                <img class="pena" src="/kurikulum/seni/pena.svg" width="16" height="45" alt=""/>
                {if let Some(profil) = profil {
                    view! {
                        <div><strong>"Dikembangkan oleh "<a href="https://irsyads.com/id">"Irsyads"</a></strong>
                        <a href=Halaman::Wakakur.jalur()>{move || profil.nama()}</a></div>
                    }.into_any()
                } else {
                    view! { <div><strong>"Mitra digital "<a href="https://irsyads.com">"irsyads.com"</a></strong></div> }.into_any()
                }}
            </div>
            <a href="https://curriculum.irsyads.com/">"Curriculum"</a>
            <a href="https://academy.irsyads.com">"Academy"</a>
            <a href=Halaman::Cek.jalur()>"Periksa dokumen"</a>
            <a href=Halaman::Sunting.jalur()>"Sunting isi"</a>
            <a href="https://irsyads.com/id/privacy">"Privasi"</a>
        </footer>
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
            "/kurikulum/sop/Salah_Kode",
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
