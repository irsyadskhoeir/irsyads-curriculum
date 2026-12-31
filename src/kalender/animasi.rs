//! Dekorasi bersumber dari jenis dan judul publik. Angka dekoratif tidak mewakili nilai murid.
use super::{Jenis, Kegiatan};
use leptos::prelude::*;

const KUNCI: &str = "kurikulum:kalender:gerak";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Adegan {
    Ujian,
    Libur,
    Belajar,
    Acara,
    Tenang,
}

impl Adegan {
    pub(super) fn pilih(agenda: &[&Kegiatan]) -> Self {
        // Beberapa ujian, misalnya tahfiz dan asrama, tercatat sebagai kegiatan atau pembelajaran.
        if agenda.iter().any(|e| {
            let judul = e.judul.to_lowercase();
            e.jenis == Jenis::Penilaian
                || judul.split(|c: char| !c.is_alphanumeric()).any(|w| {
                    matches!(
                        w,
                        "ujian"
                            | "asesmen"
                            | "tes"
                            | "asas"
                            | "sts"
                            | "ulangan"
                            | "rapor"
                            | "evaluasi"
                    )
                })
        }) {
            Self::Ujian
        } else if agenda.iter().any(|e| e.jenis == Jenis::Libur) {
            Self::Libur
        } else if agenda.iter().any(|e| e.jenis == Jenis::Belajar) {
            Self::Belajar
        } else if agenda.is_empty() {
            Self::Tenang
        } else {
            Self::Acara
        }
    }
    pub(super) fn kelas(self) -> &'static str {
        match self {
            Self::Ujian => "ujian",
            Self::Libur => "liburan",
            Self::Belajar => "ilmu",
            Self::Acara => "pesta",
            Self::Tenang => "tenang",
        }
    }
    // Hanya berkas SVG statis milik aplikasi yang disisipkan.
    pub(super) fn gambar(self) -> impl IntoView {
        let svg = match self {
            Self::Ujian => include_str!("ilustrasi/ujian.svg"),
            Self::Libur => include_str!("ilustrasi/libur.svg"),
            Self::Belajar => include_str!("ilustrasi/buku.svg"),
            Self::Acara => include_str!("ilustrasi/piala.svg"),
            Self::Tenang => "",
        };
        view! {<div aria-hidden="true" class="kal-gambar" inner_html=svg></div>}
    }

    pub(super) fn efek(self) -> impl IntoView {
        let bentuk = match self {
            Self::Ujian => ["A+", "✓", "100", "★", "A+", "✓", "A", "✦"],
            Self::Libur => ["✧", "☼", "✦", "✧", "☀", "✦", "✧", "☼"],
            Self::Belajar => ["Σ", "π", "✦", "√", "β", "∞", "∫", "✧"],
            Self::Acara => ["✦", "★", "✧", "✶", "★", "✦", "✧", "✷"],
            Self::Tenang => return ().into_any(),
        };
        view! {
            <div class="kal-hujan" data-efek=self.kelas() aria-hidden="true">
                {(0..28).map(|i|{
                    let gaya=format!("--x:{}%;--awal:{}ms;--laju:{}ms;--miring:{}deg;--ukuran:{}px;--angin:{}px",
                        (i*37+3)%100,(i*187)%1610-900,2450+i*147%1610,i*17%60-30,14+(i*11)%22,i*23%90-45);
                    view!{ <i style=gaya>{bentuk[usize::try_from(i%8).unwrap()]}</i> }
                }).collect_view()}
            </div>
        }.into_any()
    }
}

pub(super) fn jeda() -> RwSignal<bool> {
    RwSignal::new(
        window()
            .local_storage()
            .ok()
            .flatten()
            .and_then(|s| s.get_item(KUNCI).ok().flatten())
            .as_deref()
            == Some("jeda"),
    )
}

pub(super) fn kontrol(jeda: RwSignal<bool>) -> impl IntoView {
    let label = move || {
        if jeda.get() {
            "Aktifkan animasi"
        } else {
            "Matikan animasi"
        }
    };
    view! {
        <button class="kal-gerak" title=label aria-label=label
            on:click=move |_|{
                jeda.update(|v|*v= !*v);
                if let Ok(Some(s))=window().local_storage(){
                    let _=s.set_item(KUNCI,if jeda.get_untracked(){"jeda"}else{"aktif"});
                }
            }>
            <svg viewBox="0 0 20 20" width="17" height="17" fill="currentColor" aria-hidden="true">
              <path d=move||if jeda.get(){"M5 3L17 10 5 17Z"}else{"M4 3H8V17H4ZM12 3H16V17H12Z"}/>
            </svg>
        </button>
    }
}
pub(super) fn langit() -> impl IntoView {
    view! {
        <div class="kal-langit" aria-hidden="true">
            <div class="kal-fajar"></div>
            <div class="kal-kabut"></div>
            <div class="kal-terbang" inner_html=include_str!("ilustrasi/langit.svg")></div>
            {(0..22).map(|i|{
                let gaya=format!("left:{}%;top:{}%;animation-delay:-{}ms;--t:{}s;--besar:{}px",
                    2+(i*41)%96, 1+(i*47)%95, i*1337%7100,6+i%6,2+i*13%6);
                view!{<i style=gaya></i>}
            }).collect_view()}
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::Kepastian;
    #[test]
    fn pilihan_menyesuaikan_judul_dan_jenis() {
        let mut e = Kegiatan {
            mulai: String::new(),
            selesai: String::new(),
            judul: "Ujian tahfiz".into(),
            jenis: Jenis::Belajar,
            kepastian: Kepastian::Rencana,
            catatan: String::new(),
        };
        assert_eq!(Adegan::pilih(&[]), Adegan::Tenang);
        assert_eq!(Adegan::pilih(&[&e]), Adegan::Ujian);
        e.judul = "Kelas bahasa".into();
        assert_eq!(Adegan::pilih(&[&e]), Adegan::Belajar);
        e.jenis = Jenis::Libur;
        e.catatan = "Tidak ada ASAS".into();
        assert_eq!(Adegan::pilih(&[&e]), Adegan::Libur);
        let mut ujian = e.clone();
        ujian.judul = "Persiapan".into();
        ujian.jenis = Jenis::Penilaian;
        assert_eq!(Adegan::pilih(&[&e, &ujian]), Adegan::Ujian);
        e.jenis = Jenis::Kegiatan;
        assert_eq!(Adegan::pilih(&[&e]), Adegan::Acara);
    }
}
