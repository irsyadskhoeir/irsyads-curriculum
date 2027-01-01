use super::model::{alamat, kode, pekan};
use super::{parameter, pilihan, HARI, KELAS};
use crate::{
    api::{self, param},
    data::{Jenis, Kalender},
    visual::ikon,
    Halaman,
};
use leptos::prelude::*;
use std::time::Duration;

pub(super) struct Waktu {
    pub hari: usize,
    tanggal: String,
    jam: String,
}
pub(super) fn wib() -> Waktu {
    let d = js_sys::Date::new(&(js_sys::Date::now() + 25_200_000.).into());
    Waktu {
        hari: ((d.get_utc_day() + 6) % 7) as usize,
        tanggal: format!(
            "{:04}-{:02}-{:02}",
            d.get_utc_full_year(),
            d.get_utc_month() + 1,
            d.get_utc_date()
        ),
        jam: format!("{:02}.{:02}", d.get_utc_hours(), d.get_utc_minutes()),
    }
}

pub fn jadwal(agenda: Memo<Kalender>) -> AnyView {
    let kini = RwSignal::new(wib());
    if let Ok(timer) = set_interval_with_handle(
        move || {
            kini.try_set(wib());
        },
        Duration::from_secs(30),
    ) {
        on_cleanup(move || timer.clear());
    }
    let h = RwSignal::new(
        parameter("hari", &HARI)
            .unwrap_or_else(|| kini.with_untracked(|w| if w.hari < 5 { w.hari } else { 0 })),
    );
    let k = RwSignal::new(parameter("kelas", &KELAS).unwrap_or_default());
    let pilih = param("jp").parse::<u8>().ok().filter(|&n| n > 0);
    let tujuan = (h.get_untracked(), k.get_untracked());
    let mode = RwSignal::new(usize::from(param("tampilan") == "pekan"));
    if let Some(n) = pilih {
        request_animation_frame(move || {
            if let Some(el) = document().get_element_by_id(&format!("jp-{n}")) {
                el.scroll_into_view();
            }
        });
    }
    let libur = Memo::new(move |_| {
        kini.with(|w| {
            agenda.with(|a| {
                a.kegiatan
                    .iter()
                    .find(|e| {
                        e.jenis == Jenis::Libur && e.mulai <= w.tanggal && e.selesai >= w.tanggal
                    })
                    .map(|e| format!("{} ({})", e.judul, a.status.label()))
            })
        })
    });
    view!{
        <div class="kb-alat">
            {pilihan("Kelas",KELAS,k)}
            {pilihan("Tampilan",["Harian","Sepekan"],mode)}
        </div>
        <div class="kb-hari" hidden=move ||mode.get()!=0>
            {pilihan("Hari belajar",HARI,h)}
        </div>
        {move ||libur.get().filter(|_| mode.get()==0 && h.get()==kini.with(|w|w.hari)).map(|teks|view!{
            <p class="kb-catatan">"Kalender hari ini mencatat "{teks}". Jadwal reguler di bawah tetap ditampilkan. "<a href=Halaman::Kalender.jalur()>"Lihat kalender"</a></p>
        })}
        {move ||{
            let kelas=k.get();
            if mode.get()==1{return sepekan(kelas);}
            let hari=h.get();
            let jp=if tujuan==(hari,kelas){pilih}else{None};
            let daftar=&pekan().hari[hari];
            let jumlah=daftar.iter().filter(|s|!s.kelas.is_empty()).count();
            view!{
                <div class="kb-isi">
                    <section class="kb-panel kb-harian">
                        <div class="kb-kepala">
                            <h2 aria-live="polite">{format!("{} · Kelas {}",HARI[hari],KELAS[kelas])}</h2>
                            <span>{format!("{jumlah} JP mapel")}</span>
                        </div>
                        {daftar.iter().enumerate().map(|(posisi,s)|{
                            let aktif=move||kini.with(|w|w.hari==hari && w.jam>=s.mulai && w.jam<s.akhir)&&libur.get().is_none();
                            let baris=if s.kelas.is_empty(){
                                view!{
                                    <div class="kb-baris kb-jeda" class:kb-kini=aktif>
                                        <span class="kb-waktu">{format!("{} – {}",s.mulai,s.akhir)}</span>
                                        <span class="kb-urut">{if s.jp==0{"◇"}else{"01"}}</span>
                                        <div><strong>{s.umum.clone()}</strong>
                                        {(s.jp==1).then(||view!{<small>"Kegiatan bersama sesuai pengumuman madrasah"</small>})}</div>
                                    </div>
                                }.into_any()
                            }else{
                                pelajaran(hari,kelas,posisi,jp,aktif)
                            };
                            baris
                        }).collect_view()}
                    </section>
                    {ringkasan(hari,kelas,kini)}
                </div>
            }.into_any()
        }}
    }.into_any()
}

fn pelajaran(
    h: usize,
    k: usize,
    posisi: usize,
    fokus: Option<u8>,
    aktif: impl Fn() -> bool + Copy + Send + Sync + 'static,
) -> AnyView {
    let s = &pekan().hari[h][posisi];
    let (n, mapel) = &s.kelas[k];
    let nomor = kode(*n);
    let jp = s.jp;
    let judul = format!("{} · {} · {} · JP {jp}", KELAS[k], HARI[h], mapel);
    let pilihan = Some(jp) == fokus;
    let sini = format!(
        "{}/?guru={nomor}",
        Halaman::Matriks.jalur().trim_end_matches('/')
    );
    view!{
        <details id=format!("jp-{jp}") class="kb-slot" class:kb-kini=aktif open=pilihan>
            <summary class="kb-baris">
                <span class="kb-waktu">{format!("{} – {}",s.mulai,s.akhir)}</span>
                <span class="kb-urut"><span class="kb-sr">"Jam ke-"</span>{format!("{jp:02}")}</span>
                <strong>{mapel.clone()}{move||aktif().then(||view!{<small>"Sedang berlangsung"</small>})}</strong>
                <span class="kb-kode">{nomor.clone()}</span>{ikon("down")}
            </summary>
            <div class="kb-detail">
                <a href=sini>{format!("Matriks {nomor}")}{ikon("right")}</a>
                {aksi_ajar(&judul,k,jp,mapel)}
                {super::tukar::pembanding(h,k,posisi)}
            </div>
        </details>
    }.into_any()
}

fn aksi_ajar(judul: &str, k: usize, jp: u8, mapel: &str) -> impl IntoView {
    let encode = |s: &str| {
        js_sys::encode_uri_component(s)
            .as_string()
            .unwrap_or_default()
    };
    let tujuan = Halaman::Ajuan.jalur();
    let info = encode(judul);
    let jam = encode(&format!("{mapel} · JP {jp}"));
    view! {
        <a href=format!("{tujuan}?baru=jurnal&kelas={info}")>"Isi jurnal"</a>
        <a href=format!("{tujuan}?baru=izin-guru&kelas={info}")>"Ajukan izin"</a>
        <a href=format!("{tujuan}?baru=tukar-jam&kelas={}&jam={jam}",KELAS[k])>"Tukar jam"</a>
    }
}

fn ringkasan(h: usize, k: usize, kini: RwSignal<Waktu>) -> impl IntoView {
    let slots = &pekan().hari[h];
    let jumlah = slots.iter().filter(|s| s.jp > 0).count();
    let mapel = slots
        .iter()
        .filter_map(|s| s.kelas.get(k).map(|(_, m)| m))
        .collect::<std::collections::BTreeSet<_>>();
    let sesi = expect_context::<api::Sinyal>();
    view! {
        <aside class="kb-sisi">
            <section class="kb-panel kb-samping">
                <p class="kb-label">"Ringkasan hari"</p>
                <h2>{HARI[h]}<small>{move ||kini.with(|w|format!("{} WIB",w.jam))}</small></h2>
                <div class="kb-stat"><div><strong>{jumlah}</strong><span>"Jam pelajaran"</span></div>
                <div><strong>{mapel.len()}</strong><span>"Mata pelajaran"</span></div></div>
                <p>"Pilih jam pelajaran untuk melihat matriks pengampu, mengisi jurnal, atau mengajukan izin dan tukar jam."</p>
                <a href=Halaman::Matriks.jalur()>"Matriks guru"{ikon("right")}</a>
                <a href=Halaman::Kalender.jalur()>"Kalender akademik"{ikon("right")}</a>
            </section>
            <section class="kb-panel kb-samping">
                <p class="kb-label">"Piket harian"</p>
                <h3>{HARI[h]}</h3>
                {pekan().guru.iter().enumerate().filter(|(_,g)|g.piket==Some(h)).map(|(i,g)|{
                    let c=kode(i+1);
                    view!{<a href=format!("{}?guru={c}",Halaman::Matriks.jalur())>{g.bidang.clone()}<span class="kb-kode">{c.clone()}</span></a>}
                }).collect_view()}
                <small>"Empat wakamad juga bertugas piket setiap hari."</small>
                <a href=format!("{}?guru=piket&hari={}",Halaman::Matriks.jalur(),HARI[h])>{format!("Semua petugas {}",HARI[h])}{ikon("right")}</a>
                <a href=format!("{}?baru=piket",Halaman::Ajuan.jalur())>"Catatan piket"{ikon("right")}</a>
                {move ||sesi.with(|s|(s["user"]["must_change"]!=false).then(||view!{<small>"Jurnal, catatan dan ajuan memerlukan akun tim."</small>}))}
            </section>
            <section class="kb-panel kb-samping">
                <p class="kb-label">"Ruang tim"</p>
                <h3>"Riwayat mengajar"</h3>
                { [("jurnal","Jurnal mengajar"),("piket","Riwayat piket"),("jadwal","Izin dan tukar jam")].map(|(jenis,nama)|view!{
                    <a href=format!("{}?riwayat={jenis}",Halaman::Ajuan.jalur())>{nama}{ikon("right")}</a>
                }) }
            </section>
        </aside>
    }
}

fn sepekan(k: usize) -> AnyView {
    view!{
        <div class="kb-kepala"><h2 aria-live="polite">{format!("Sepekan · Kelas {}",KELAS[k])}</h2>
            <span>"50 JP mapel + 1 JP bersama"</span>
        </div>
        <div class="kb-pekan">
            {HARI.into_iter().enumerate().map(|(h,nama)|view!{
                <section class="kb-panel">
                    <h3>{nama}</h3>
                    {pekan().hari[h].iter().filter(|s|s.jp>0).map(|s|{
                        if let Some((n,m))=s.kelas.get(k){
                            view!{<a href=alamat(h,k,s.jp)><small>{format!("JP {} · {} · {}",s.jp,s.mulai,kode(*n))}</small>{m.clone()}</a>}.into_any()
                        }else{view!{<div><small>"JP 1 · 07.00"</small>{s.umum.clone()}</div>}.into_any()}
                    }).collect_view()}
                </section>
            }).collect_view()}
        </div>
    }.into_any()
}
