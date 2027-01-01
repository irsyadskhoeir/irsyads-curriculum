//! Jadwal reguler madrasah. Tidak menyimpan identitas atau status presensi.
mod kelas;
mod matriks;
mod model;
mod tukar;

use crate::{api, data::Kalender, visual::ikon, Halaman};
use leptos::prelude::*;
use model::{pekan, ASRAMA, HARI, KELAS};

pub fn halaman(h: &Halaman, agenda: fn() -> Memo<Kalender>) -> AnyView {
    let halaman =
        if *h == Halaman::Jadwal && window().location().hash().as_deref() == Ok("#tab-matriks") {
            Halaman::Matriks
        } else {
            h.clone()
        };
    let (judul, catatan, arab, isi) = match halaman {
        Halaman::Jadwal => (
            "Jadwal mengajar",
            "Kelas X · Senin–Jumat · 40 menit per JP",
            "الجدول الدراسي",
            kelas::jadwal(agenda()),
        ),
        Halaman::Matriks => (
            "Matriks guru",
            "Jam mengajar dan tugas mingguan kelas X",
            "جدول المعلّمين",
            matriks::tampil(),
        ),
        Halaman::Asrama => (
            "Rutinitas asrama",
            "Kegiatan harian dari pagi hingga malam",
            "البرنامج اليومي",
            asrama(),
        ),
        Halaman::Klinik => (
            "Klinik pembelajaran",
            "Rujukan guru dan belajar pilihan",
            "عيادة التعلّم",
            klinik(),
        ),
        _ => unreachable!(),
    };
    let menu = [
        (Halaman::Jadwal, "Jadwal kelas"),
        (Halaman::Matriks, "Matriks guru"),
        (Halaman::Asrama, "Asrama"),
        (Halaman::Klinik, "Klinik"),
    ];
    view!{
        <div class="kbm">
            <section class="kb-hero">
                <div class="kb-langit" aria-hidden="true"><i></i><b></b></div>
                <div class="kb-pesan">
                    <div class="kb-meta"><span>"MA ICN"</span><span>{pekan().tahun.clone()}</span><span>"WIB"</span></div>
                    <h1>{judul}</h1><p>{catatan}</p>
                </div>
                <span lang="ar" dir="rtl">{arab}</span>
            </section>
            <div class="kb-navigasi">
                <div role="navigation" aria-label="Jadwal dan layanan belajar">
                    {menu.map(|(tujuan,nama)|view!{
                        <a href=tujuan.jalur() aria-current=(tujuan==halaman).then_some("page")>{nama}</a>
                    })}
                </div>
                <button class="kb-cetak" title="Cetak tampilan ini" aria-label="Cetak tampilan ini" on:click=move |_|{let _=window().print();}>
                    <svg width="19" height="19" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linejoin="round" aria-hidden="true"><path d="M6 8V3h12v5M6 17H3V8h18v9h-3M6 14h12v7H6zm11-3h1"/></svg>
                    <span>"Cetak"</span>
                </button>
            </div>
            {isi}
            <p class="kb-sumber">"Sumber · Portal akademik MA ICN "{pekan().tahun.clone()}". Jam tercantum dalam WIB. Perubahan khusus mengikuti pemberitahuan madrasah."</p>
        </div>
    }.into_any()
}

fn pilihan<const N: usize>(
    label: &'static str,
    opsi: [&'static str; N],
    aktif: RwSignal<usize>,
) -> impl IntoView {
    view! {
        <div class="kb-pilih" role="group" aria-label=label>
            {opsi.into_iter().enumerate().map(|(i,n)|view!{
                <button aria-pressed=move || (aktif.get()==i).to_string() on:click=move |_| aktif.set(i)>{n}</button>
            }).collect_view()}
        </div>
    }
}

fn parameter(kunci: &str, daftar: &[&str]) -> Option<usize> {
    let nilai = api::param(kunci);
    daftar.iter().position(|s| s.eq_ignore_ascii_case(&nilai))
}

fn asrama() -> AnyView {
    let grup = RwSignal::new(match kelas::wib().hari {
        4 => 1,
        5 => 2,
        _ => 0,
    });
    view!{
        <div class="kb-alat">{pilihan("Kelompok hari",ASRAMA,grup)}</div>
        <p class="kb-catatan">"Rutinitas asrama menggunakan pembagian waktu tersendiri. Untuk jam mengajar, ikuti "<a href=Halaman::Jadwal.jalur()>"jadwal kelas"</a>"."</p>
        {move || {
            let n=grup.get();
            view!{
                <section class="kb-panel kb-rutin">
                    <div class="kb-kepala"><h2>{ASRAMA[n]}</h2><span>{format!("{} kegiatan",pekan().asrama[n].len())}</span></div>
                    {pekan().asrama[n].iter().map(|r|view!{
                        <div class="kb-baris">
                            <span class="kb-waktu">{r.waktu.clone()}</span>
                            <div><strong>{r.kegiatan.clone()}</strong><small>{r.catatan.clone()}</small></div>
                        </div>
                    }).collect_view()}
                </section>
            }
        }}
    }.into_any()
}

fn klinik() -> AnyView {
    let kelas = RwSignal::new(parameter("kelas", &KELAS).unwrap_or_default());
    let mapel = RwSignal::new(0_usize);
    let tujuan = move || {
        format!(
            "{}/?baru=klinik&kelas={}&mapel={}",
            Halaman::Ajuan.jalur().trim_end_matches('/'),
            KELAS[kelas.get()],
            js_sys::encode_uri_component(&pekan().guru[mapel.get()].bidang)
                .as_string()
                .unwrap_or_default()
        )
    };
    view!{
        <div class="kb-isi">
            <section class="kb-panel kb-klinik">
                <h2>"Pilih layanan klinik"</h2>
                <p>"Gunakan jadwal khusus klinik untuk merencanakan sesi bersama pengampu. Waktu di bawah ini belum menunjukkan ketersediaan tempat."</p>
                <div class="kb-sesi"><strong>"Senin malam"</strong><span>"20.30 – 21.30 WIB"</span></div>
                <div class="kb-sesi"><strong>"Selasa sore"</strong><span>"16.15 – 17.00 WIB"</span></div>
                <p>"Blok klinik pada jadwal kelas hari Senin dimulai pukul 20.00. Sesi pada daftar klinik dimulai pukul 20.30. Pastikan waktu bersama pengelola."</p>
                <h3>"Siapkan ajuan"</h3>
                {pilihan("Kelas klinik",KELAS,kelas)}
                <label>"Mata pelajaran"
                    <select on:change=move |e|{
                        if let Ok(n)=event_target_value(&e).parse::<usize>(){
                            if n<pekan().guru.len(){mapel.set(n);}
                        }
                    }>
                        {pekan().guru.iter().enumerate().map(|(n,g)|view!{<option value=n.to_string()>{g.bidang.clone()}</option>}).collect_view()}
                    </select>
                </label>
                <a class="btn" href=tujuan>"Lanjut ke Ajuan"{ikon("right")}</a>
                <small>"Masuk sebagai tim untuk memilih tanggal dan melengkapi formulir."</small>
            </section>
            <aside class="kb-panel kb-samping">
                <h2>"Ketentuan"</h2>
                <ul>
                    <li>"Satu mata pelajaran maksimal sekali per kelas setiap minggu."</li>
                    <li>"Kelas berbeda dapat belajar bersamaan jika pengampunya berbeda."</li>
                    <li>"Hanya satu pilihan disetujui per kelas pada setiap sesi."</li>
                    <li>"Lengkapi sesi yang telah disetujui dengan tindak lanjut atau bukti asesmen."</li>
                </ul>
                <a href=Halaman::Dokumen("sop-kur-17".into()).jalur()>"Baca SOP klinik"{ikon("right")}</a>
                <a href=format!("{}?riwayat=klinik",Halaman::Ajuan.jalur())>"Riwayat klinik di Ruang tim"{ikon("right")}</a>
            </aside>
        </div>
    }.into_any()
}
