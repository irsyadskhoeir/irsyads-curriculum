use super::{
    model::{alamat, cocok, kode, pekan, per_hari, Guru},
    HARI, KELAS,
};
use crate::{api::param, visual::ikon, Halaman};
use leptos::prelude::*;

fn saringan(
    label: &'static str,
    opsi: &'static [&'static str],
    nilai: RwSignal<String>,
) -> impl IntoView {
    view! {
        <select aria-label=label prop:value=move ||nilai.get() on:change=move|e|nilai.set(event_target_value(&e))>
            <option value="">{label}</option>
            {opsi.iter().map(|s|view!{
                <option value=*s selected=*s==nilai.get_untracked()>{*s}</option>
            }).collect_view()}
        </select>
    }
}

pub fn tampil() -> AnyView {
    let kueri = RwSignal::new(param("guru").chars().take(60).collect::<String>());
    let kelas = RwSignal::new(String::new());
    let hari = RwSignal::new(
        super::parameter("hari", &HARI)
            .map_or("", |i| HARI[i])
            .to_owned(),
    );
    let tugas = RwSignal::new(String::new());
    let urut = RwSignal::new(String::new());
    let hasil = Memo::new(move |_| {
        let cari = kueri.get();
        let k = kelas.get();
        let h = hari.get();
        let piket = !tugas.get().is_empty()
            || cari
                .split_whitespace()
                .any(|s| s.eq_ignore_ascii_case("piket"));
        let mut daftar = pekan()
            .guru
            .iter()
            .enumerate()
            .filter(|(i, g)| {
                cocok(i + 1, g, &cari)
                    && HARI.iter().enumerate().any(|(d, nama)| {
                        (h.is_empty() || *nama == h)
                            && (!piket || g.bertugas(d))
                            && ((piket && k.is_empty())
                                || pekan().hari[d].iter().any(|s| {
                                    s.kelas.iter().enumerate().any(|(j, (n, _))| {
                                        *n == i + 1 && (k.is_empty() || k == KELAS[j])
                                    })
                                }))
                    })
            })
            .map(|(i, _)| i)
            .collect::<Vec<_>>();
        match urut.get().as_str() {
            "JP terbanyak" => daftar.sort_by_key(|&i| std::cmp::Reverse(pekan().guru[i].jp)),
            "Mata pelajaran" => daftar.sort_by_key(|&i| &pekan().guru[i].bidang),
            _ => {}
        }
        daftar
    });
    view!{
        <div class="kb-filter">
            <label>{ikon("search")}
                <input type="search" aria-label="Cari pengampu" placeholder="Kode, mapel, atau tugas…" maxlength="60"
                    prop:value=move||kueri.get() on:input=move|e|kueri.set(event_target_value(&e))/>
            </label>
            {saringan("Semua hari",&HARI,hari)}
            {saringan("Semua kelas",&KELAS,kelas)}
            {saringan("Semua tugas",&["Piket"],tugas)}
            {saringan("Urutan kode",&["JP terbanyak","Mata pelajaran"],urut)}
            <button on:click=move |_|{kueri.set(String::new());kelas.set(String::new());hari.set(String::new());tugas.set(String::new());urut.set(String::new());}>"Atur ulang"</button>
        </div>
        <div class="kb-kepala">
            <h2 role="status">{move ||hasil.with(|v|format!("{} pengampu",v.len()))}</h2>
            <span>{move ||hasil.with(|v|format!("{} JP/pekan · semua kelas",v.iter().map(|&i|pekan().guru[i].jp).sum::<usize>()))}</span>
        </div>
        <p class="kb-panduan">"Ketuk kelas untuk membuka jam pelajaran. Filter memilih pengampu. Kolom JP menghitung seluruh jam mengajar mereka dalam sepekan."</p>
        {move ||{
            let v=hasil.get();
            if v.is_empty(){return view!{<div class="kb-panel kb-kosong">"Tidak ada pengampu yang sesuai. Coba kode G01 atau pilih hari lain."</div>}.into_any();}
            view!{
                <div class="kb-panel kb-matriks">
                    <div class="kb-grid kb-kolom" aria-hidden="true"><span>"Pengampu"</span>{HARI.map(|h|view!{<span>{h}</span>})}<span>"JP"</span></div>
                    {v.into_iter().map(|i|baris(i+1,&pekan().guru[i],hari,kelas)).collect_view()}
                </div>
            }.into_any()
        }}
        <p class="kb-panduan">"Kode G01–G21 mengikuti nomor urut matriks. Nama pribadi tidak ditampilkan. Tanda pisah berarti tidak ada JP mengajar. Tugas piket tidak menambah JP."</p>
    }.into_any()
}

fn baris(
    n: usize,
    g: &'static Guru,
    hari: RwSignal<String>,
    kelas: RwSignal<String>,
) -> impl IntoView {
    let id = kode(n);
    view! {
        <article class="kb-grid kb-guru">
            <div class="kb-nama">
                <a href=format!("{}?guru={id}",Halaman::Matriks.jalur()) aria-label=format!("Buka jadwal {id}")><span class="kb-kode">{id.clone()}</span></a>
                <h3>{g.bidang.clone()}</h3>
                {(!g.tugas.is_empty()).then(||view!{<small>{g.tugas.clone()}</small>})}
            </div>
            {HARI.into_iter().enumerate().map(|(i,h)|{
                let jam=per_hari(i,n);
                let kosong=jam.is_empty() && g.piket!=Some(i);
                view!{
                    <div class="kb-sel" class:kb-bebas=kosong>
                        <small class="kb-namahari">{h}</small>
                        {kosong.then_some("—")}
                        {(g.piket==Some(i)).then(||view!{<small class="kb-piket">"Piket"</small>})}
                        {jam.into_iter().map(|b|{
                            let nama=KELAS[b.kelas];
                            let rentang=b.rentang();
                            let judul=format!("{h}, kelas {nama}, JP {rentang}, {} WIB",b.waktu());
                            view!{
                                <a href=alamat(i,b.kelas,b.awal) title=judul.clone() aria-label=judul
                                    class:kb-cocok=move ||{
                                        let k=kelas.get();let d=hari.get();
                                        (!d.is_empty()||!k.is_empty()) && (k.is_empty()||k==nama) && (d.is_empty()||d==h)
                                    }>
                                    <b>{nama}</b><span>{format!("JP {rentang}")}</span>
                                </a>
                            }
                        }).collect_view()}
                    </div>
                }
            }).collect_view()}
            <strong class="kb-total" aria-label=format!("{} jam pelajaran sepekan",g.jp)>{g.jp}<span>" JP"</span></strong>
        </article>
    }
}
