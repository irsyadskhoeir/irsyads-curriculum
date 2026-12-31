//! Hanya biografi publik yang diterbitkan oleh pengelola.
use crate::{api, visual::ikon, Halaman};
use leptos::prelude::*;

#[derive(Clone, Copy)]
pub struct Profil(api::Sinyal);

pub fn data() -> Profil {
    Profil(api::ambil("profil.json"))
}
impl Profil {
    fn isi(self, key: &str) -> String {
        self.0.with(|d| api::teks(&d[key]))
    }
    pub fn nama(self) -> String {
        let nama = self.isi("nama");
        if nama.is_empty() {
            "Wakakur MA ICN".into()
        } else {
            nama
        }
    }
    fn foto(self) -> impl IntoView {
        move || {
            if self.isi("nama").is_empty() {
                view! {<img class="segel" src="/kurikulum/seni/icn.png" alt="Logo MA ICN"/>}
                    .into_any()
            } else {
                view!{<img width="480" height="480" loading="lazy" class="potret" src="/kurikulum/potret.webp" alt=format!("Potret {}",self.nama())/>}.into_any()
            }
        }
    }
}
pub fn kartu() -> AnyView {
    let p = expect_context::<Profil>();
    view! {
        <aside class="wakil">
            <div class="baris"><h2>"Profil Wakakur"</h2></div>
            <a class="foto-profil" href=Halaman::Wakakur.jalur()>
                {p.foto()}
                <div><span class="label">"Bidang Kurikulum"</span>
                <h3>{move ||p.nama()}</h3>
                <span>"Lihat profil "{ikon("right")}</span></div>
            </a>
        </aside>
    }
    .into_any()
}
pub fn halaman() -> AnyView {
    let p = expect_context::<Profil>();
    let detail = move |judul: &'static str, key: &'static str| {
        move || {
            let teks = p.isi(key);
            (!teks.is_empty())
                .then(|| view! {<article class="panel"><h3>{judul}</h3><p>{teks}</p></article>})
        }
    };
    view!{
        <section class="biografi">
            <div class="pigura">{p.foto()}</div>
            <div class="identitas">
                <span class="label"><span class="pendek"></span>"Profil Wakakur · MA ICN"</span>
                <h1>{move||p.nama()}</h1>
                <strong>{move||p.isi("gelar")}</strong>
                <p>{move||p.isi("ringkas")}</p>
                <div class="aksi">
                    <a class="btn" href="https://portfolio.irsyads.com/id/about">"Portofolio "{ikon("up")}</a>
                    <a class="garis" href="https://portfolio.irsyads.com/id/cv">"Riwayat hidup "{ikon("up")}</a>
                </div>
            </div>
        </section>
        <div class="tiga rekam">
            {detail("Pendidikan","pendidikan")}
            {detail("Bidang kajian","fokus")}
            <article class="panel"><h3>"Pengembang portal"</h3><p>"Irsyads · "{move||p.nama()}</p><a class="balik" href="https://irsyads.com/id">"Jelajahi Irsyads "{ikon("up")}</a></article>
        </div>
    }.into_any()
}
