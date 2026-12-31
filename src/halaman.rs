use leptos::prelude::*;

use crate::{
    data::{self, Bagian, BukuSop, Dokumen, Jenis, Kalender, Kegiatan, Langkah, Status},
    muat::{muat, Muatan},
    sunting::Sunting,
    Halaman,
};

pub(crate) fn tampil(halaman: &Halaman) -> AnyView {
    match halaman {
        Halaman::Beranda => beranda().into_any(),
        Halaman::Kalender => view! { <HalamanKalender/> }.into_any(),
        Halaman::Sop => view! { <DaftarSop/> }.into_any(),
        Halaman::Dokumen(kode) => view! { <HalamanDokumen kode=kode.clone()/> }.into_any(),
        Halaman::Sunting => view! { <Sunting/> }.into_any(),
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

fn belum<T>(muatan: &Muatan<T>) -> AnyView {
    match muatan {
        Muatan::Gagal => view! { <p class="kabar" role="alert">"Isi belum bisa dimuat. Periksa sambungan internet, lalu muat ulang halaman."</p> }.into_any(),
        _ => view! { <p class="kabar" role="status">"Memuat…"</p> }.into_any(),
    }
}

fn beranda() -> impl IntoView {
    view! {
        <h1>"Ruang kurikulum"</h1>
        <p class="pengantar">"Kalender akademik dan buku SOP MA Insan Cendekia Nusantara. Setiap dokumen menyebut apakah isinya masih usulan atau sudah disahkan."</p>
        <ul class="pintu">
            <li><a href=Halaman::Kalender.jalur()><strong>"Kalender akademik"</strong><span>"Jadwal belajar, penilaian, libur, dan kegiatan"</span></a></li>
            <li><a href=Halaman::Sop.jalur()><strong>"Buku SOP"</strong><span>"Prosedur kerja dan aturan bidang kurikulum"</span></a></li>
        </ul>
    }
}

/// Tanggal hari ini menurut perangkat, dalam bentuk `2026-07-13`.
pub(crate) fn hari_ini() -> String {
    let kini = js_sys::Date::new_0();
    format!(
        "{:04}-{:02}-{:02}",
        kini.get_full_year(),
        kini.get_month() + 1,
        kini.get_date()
    )
}

fn kegiatan(e: Kegiatan) -> impl IntoView {
    view! {
        <li><p class="waktu">{data::rentang(&e.mulai, &e.selesai)}</p>
            <div><h3>{e.judul}</h3><p class="jenis">{e.jenis.label()}" · "{e.kepastian.label()}</p>
                {(!e.catatan.is_empty()).then(|| view! { <p>{e.catatan}</p> })}</div></li>
    }
}

#[component]
fn HalamanKalender() -> impl IntoView {
    let kalender = muat::<Kalender>("kalender.json".into());
    let pilih = RwSignal::new(None::<Jenis>);
    let lama = RwSignal::new(false);
    let kini = hari_ini();
    let saring = move |jenis: Option<Jenis>, nama: &'static str| {
        view! {
            <button type="button" aria-pressed=move || (pilih.get() == jenis).to_string() on:click=move |_| pilih.set(jenis)>{nama}</button>
        }
    };
    let kelompok = move |semua: Vec<Kegiatan>| {
        let mut hasil: Vec<(String, Vec<Kegiatan>)> = Vec::new();
        for e in semua {
            if pilih.get().is_some_and(|j| j != e.jenis) || (!lama.get() && e.selesai < kini) {
                continue;
            }
            let bulan = data::bulan(&e.mulai);
            match hasil.last_mut() {
                Some((nama, isi)) if *nama == bulan => isi.push(e),
                _ => hasil.push((bulan, vec![e])),
            }
        }
        if hasil.is_empty() {
            return view! { <p class="kabar">"Tidak ada kegiatan pada pilihan ini."</p> }
                .into_any();
        }
        hasil.into_iter().map(|(bulan, isi)| view! {
            <section class="bulan"><h2>{bulan}</h2><ul>{isi.into_iter().map(kegiatan).collect_view()}</ul></section>
        }).collect_view().into_any()
    };
    view! {
        <h1>"Kalender akademik"</h1>
        {move || match kalender.get() {
            Muatan::Ada(k) if k.kegiatan.is_empty() => view! { <p class="kabar">"Kalender sedang disiapkan dan belum ditayangkan di sini."</p> }.into_any(),
            Muatan::Ada(k) => {
                let kelompok = kelompok.clone();
                view! {
                    <p class="pengantar">"MA Insan Cendekia Nusantara, tahun pelajaran "{k.tahun}". "{tanda(k.status)}</p>
                    {(k.status == Status::Usulan).then(|| view! { <p class="catatan">"Jadwal ini masih usulan dan bisa berubah. Tunggu surat resmi madrasah sebelum mengatur perjalanan."</p> })}
                    <div class="saring" role="group" aria-label="Jenis kegiatan">
                        {saring(None, "Semua")}{Jenis::SEMUA.map(|j| saring(Some(j), j.label())).collect_view()}
                    </div>
                    <p><button type="button" aria-pressed=move || lama.get().to_string() on:click=move |_| lama.update(|l| *l = !*l)>"Tampilkan yang sudah lewat"</button></p>
                    {move || kelompok(k.kegiatan.clone())}
                    <p class="sumber">"Versi "{k.versi}". Sumber: "{k.sumber}"."</p>
                }.into_any()
            }
            lain => belum(&lain),
        }}
    }
}

#[component]
fn DaftarSop() -> impl IntoView {
    let buku = muat::<BukuSop>("sop.json".into());
    let cari = RwSignal::new(String::new());
    let daftar = move |b: BukuSop| {
        let kata = cari.get().to_lowercase();
        let mut hasil: Vec<(String, Vec<data::Sop>)> = Vec::new();
        for d in b.dokumen {
            if !format!("{} {}", d.kode, d.judul)
                .to_lowercase()
                .contains(kata.trim())
            {
                continue;
            }
            match hasil.last_mut() {
                Some((bab, isi)) if *bab == d.bab => isi.push(d),
                _ => hasil.push((d.bab.clone(), vec![d])),
            }
        }
        if hasil.is_empty() {
            return view! { <p class="kabar">"Tidak ada dokumen yang cocok."</p> }.into_any();
        }
        hasil.into_iter().map(|(bab, isi)| view! {
            <section class="bab"><h2>{bab}</h2><ul class="pintu rapat">{isi.into_iter().map(|d| view! {
                <li><a href=Halaman::Dokumen(d.kode.clone()).jalur()><span class="kode">{d.kode.to_uppercase()}</span><strong>{d.judul}</strong></a>
                    {(d.status != b.status).then(|| tanda(d.status))}</li>
            }).collect_view()}</ul></section>
        }).collect_view().into_any()
    };
    view! {
        <h1>"Buku SOP"</h1>
        {move || match buku.get() {
            Muatan::Ada(b) if b.dokumen.is_empty() => view! { <p class="kabar">"Buku SOP sedang disiapkan dan belum ditayangkan di sini."</p> }.into_any(),
            Muatan::Ada(b) => view! {
                <p class="pengantar">"Prosedur kerja dan aturan bidang kurikulum MA Insan Cendekia Nusantara. "{b.versi.clone()}". "{tanda(b.status)}</p>
                <label class="isian cari"><span>"Cari judul atau kode"</span>
                    <input type="search" on:input=move |e| cari.set(event_target_value(&e)) prop:value=cari.get_untracked()/></label>
                {move || daftar(b.clone())}
            }.into_any(),
            lain => belum(&lain),
        }}
    }
}

fn langkah((i, l): (usize, Langkah)) -> impl IntoView {
    let rinci = [
        ("Kelengkapan", l.kelengkapan),
        ("Waktu", l.waktu),
        ("Hasil", l.hasil),
    ]
    .into_iter()
    .filter(|(_, isi)| !isi.is_empty())
    .map(|(nama, isi)| view! { <div><dt>{nama}</dt><dd>{isi}</dd></div> })
    .collect_view();
    view! {
        <li><span class="nomor" aria-hidden="true">{i + 1}</span><div>
            <p class="pelaksana">{l.pelaksana.join(", ")}{l.keputusan.then_some(" · Titik keputusan")}</p>
            <p>{l.kegiatan}</p><dl>{rinci}</dl></div></li>
    }
}

fn bagian(b: Bagian) -> impl IntoView {
    let mut baris = b.tabel.into_iter();
    let tabel = baris.next().map(|kepala| view! {
        <div class="gulir" tabindex="0" role="group" aria-label="Tabel"><table>
            <thead><tr>{kepala.into_iter().map(|x| view! { <th scope="col">{x}</th> }).collect_view()}</tr></thead>
            <tbody>{baris.map(|r| view! { <tr>{r.into_iter().map(|x| view! { <td>{x}</td> }).collect_view()}</tr> }).collect_view()}</tbody>
        </table></div>
    });
    let isi = match b.isi.len() {
        0 => ().into_any(),
        1 => view! { <p>{b.isi.into_iter().next()}</p> }.into_any(),
        _ => view! { <ul>{b.isi.into_iter().map(|x| view! { <li>{x}</li> }).collect_view()}</ul> }
            .into_any(),
    };
    view! { <section class="bagian">{(!b.judul.is_empty()).then(|| view! { <h2>{b.judul}</h2> })}{isi}{tabel}</section> }
}

#[component]
fn HalamanDokumen(kode: String) -> impl IntoView {
    let buku = muat::<BukuSop>("sop.json".into());
    let isi = muat::<Dokumen>(format!("sop/{kode}.json"));
    let kepala = {
        let kode = kode.clone();
        move || {
            match buku.get() {
            Muatan::Ada(b) => b.dokumen.into_iter().find(|d| d.kode == kode).map(|d| {
                document().set_title(&format!("{}, Irsyads Curriculum", d.judul));
                view! { <h1>{d.judul}</h1><p class="pengantar">{d.kode.to_uppercase()}" · "{d.bab}" "{tanda(d.status)}</p> }
            }),
            _ => None,
        }
        }
    };
    view! {
        <p class="kembali"><a href=Halaman::Sop.jalur()>"Semua SOP"</a></p>
        {kepala}
        {move || match isi.get() {
            Muatan::Ada(d) => {
                let alur = (!d.langkah.is_empty()).then(|| view! {
                    <section class="bagian"><h2>"Alur prosedur"</h2><ol class="langkah">{d.langkah.into_iter().enumerate().map(langkah).collect_view()}</ol></section>
                });
                view! { {alur}{d.bagian.into_iter().map(bagian).collect_view()} }.into_any()
            }
            Muatan::Gagal => view! { <p class="kabar" role="alert">"Dokumen "{kode.to_uppercase()}" tidak ditemukan atau belum bisa dimuat."</p> }.into_any(),
            lain @ Muatan::Menunggu => belum(&lain),
        }}
    }
}
