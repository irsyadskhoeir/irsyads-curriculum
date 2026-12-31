use leptos::prelude::*;

use crate::{
    data::{self, Jenis, Kegiatan, Status},
    Halaman,
};

pub(crate) fn tampil(halaman: &Halaman) -> AnyView {
    match halaman {
        Halaman::Beranda => beranda().into_any(),
        Halaman::Kalender => view! { <Kalender/> }.into_any(),
        Halaman::Sop => daftar_sop().into_any(),
        Halaman::Dokumen(kode) => dokumen(kode).into_any(),
        Halaman::TidakAda => view! {
            <h1>"Halaman ini tidak ada"</h1>
            <p class="pengantar">"Alamatnya mungkin berubah. Kalender dan buku SOP bisa dibuka dari halaman depan."</p>
            <p><a class="tombol" href=Halaman::Beranda.jalur()>"Ke halaman depan"</a></p>
        }.into_any(),
    }
}

fn tanda(status: Status) -> impl IntoView {
    view! { <span class=status.kelas()>{status.label()}</span> }
}

fn beranda() -> impl IntoView {
    let (k, s) = (data::kalender(), data::sop());
    view! {
        <h1>"Ruang kurikulum"</h1>
        <p class="pengantar">"Kalender akademik dan buku SOP dalam satu tempat. Setiap dokumen menyebut apakah isinya masih usulan atau sudah disahkan."</p>
        <ul class="pintu">
            <li><a href=Halaman::Kalender.jalur()><strong>"Kalender akademik"</strong><span>"Tahun pelajaran "{k.tahun}</span></a>{tanda(k.status)}</li>
            <li><a href=Halaman::Sop.jalur()><strong>{s.judul}</strong><span>"Prosedur kerja bidang kurikulum"</span></a>{tanda(s.status)}</li>
        </ul>
    }
}

fn kegiatan(e: Kegiatan) -> impl IntoView {
    view! {
        <li><p class="waktu">{data::rentang(&e.mulai, &e.selesai)}</p>
            <div><h3>{e.judul}</h3><p class="jenis">{e.jenis.label()}</p>
                {(!e.catatan.is_empty()).then(|| view! { <p>{e.catatan}</p> })}</div></li>
    }
}

#[component]
fn Kalender() -> impl IntoView {
    let k = data::kalender();
    let pilih = RwSignal::new(None::<Jenis>);
    let kosong = k.kegiatan.is_empty();
    let semua = StoredValue::new(k.kegiatan);
    let kelompok = move || {
        let mut hasil: Vec<(String, Vec<Kegiatan>)> = Vec::new();
        for e in semua
            .get_value()
            .into_iter()
            .filter(|e| pilih.get().is_none_or(|j| j == e.jenis))
        {
            let bulan = data::bulan(&e.mulai);
            match hasil.last_mut() {
                Some((nama, isi)) if *nama == bulan => isi.push(e),
                _ => hasil.push((bulan, vec![e])),
            }
        }
        if hasil.is_empty() {
            return view! { <p>"Tidak ada kegiatan jenis ini."</p> }.into_any();
        }
        hasil.into_iter().map(|(bulan, isi)| view! {
            <section class="bulan"><h2>{bulan}</h2><ul>{isi.into_iter().map(kegiatan).collect_view()}</ul></section>
        }).collect_view().into_any()
    };
    let saring = move |jenis: Option<Jenis>, nama: &'static str| {
        view! {
            <button type="button" aria-pressed=move || (pilih.get() == jenis).to_string() on:click=move |_| pilih.set(jenis)>{nama}</button>
        }
    };
    view! {
        <h1>"Kalender akademik"</h1>
        <p class="pengantar">"Tahun pelajaran "{k.tahun}". "{tanda(k.status)}</p>
        {if kosong {
            view! { <p class="kabar">"Kalender baru sedang disiapkan dan belum ditayangkan di sini."</p> }.into_any()
        } else {
            view! {
                <p>"Versi "{k.versi}". Sumber: "{k.sumber}"."</p>
                <div class="saring" role="group" aria-label="Jenis kegiatan">
                    {saring(None, "Semua")}{Jenis::SEMUA.map(|j| saring(Some(j), j.label())).collect_view()}
                </div>
                {kelompok}
            }.into_any()
        }}
    }
}

fn daftar_sop() -> impl IntoView {
    let buku = data::sop();
    view! {
        <h1>{buku.judul}</h1>
        <p class="pengantar">"Prosedur kerja bidang kurikulum. "{tanda(buku.status)}</p>
        {if buku.dokumen.is_empty() {
            view! { <p class="kabar">"Buku SOP baru sedang disiapkan dan belum ditayangkan di sini."</p> }.into_any()
        } else {
            view! { <p>"Versi "{buku.versi}"."</p><ol class="pintu">{buku.dokumen.into_iter().map(|d| view! {
                <li><a href=Halaman::Dokumen(d.kode).jalur()><strong>{d.judul}</strong><span>{d.ringkasan}</span></a>{tanda(d.status)}</li>
            }).collect_view()}</ol> }.into_any()
        }}
    }
}

fn dokumen(kode: &str) -> impl IntoView {
    data::sop().dokumen.into_iter().find(|d| d.kode == kode).map(|d| view! {
        <p><a href=Halaman::Sop.jalur()>"Kembali ke daftar SOP"</a></p>
        <h1>{d.judul}</h1>
        <p class="pengantar">{d.ringkasan}" "{tanda(d.status)}</p>
        {d.bagian.into_iter().map(|b| view! {
            <section class="bagian"><h2>{b.judul}</h2><ol>{b.isi.into_iter().map(|i| view! { <li>{i}</li> }).collect_view()}</ol></section>
        }).collect_view()}
    })
}
