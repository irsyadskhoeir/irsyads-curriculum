//! Navigasi ke halaman resmi. Sesi dan data tetap dikelola oleh layanan asal.
use crate::{api::Sinyal, visual::ikon, Halaman};
use leptos::{ev, html, prelude::*};

/// Halaman asal yang meminta login portal akademik.
const MASUK: [&str; 8] = [
    "jurnal",
    "karakter",
    "buku-kerja",
    "struktur",
    "program-kurikulum",
    "kurikulum",
    "admin",
    "buku-admin",
];
/// Hanya ditawarkan kepada pengelola yang sudah masuk. Halaman asal tetap memeriksa sesinya sendiri.
const PENGELOLA: [&str; 3] = ["kurikulum", "admin", "buku-admin"];

struct Bagian(
    &'static str,
    &'static [(&'static str, &'static str, &'static str)],
);

const BAGIAN: &[Bagian] = &[
    Bagian(
        "Kegiatan belajar",
        &[
            ("Jadwal mengajar", "jadwal", "kbm kelas guru"),
            (
                "Matriks guru",
                "jadwal.html#tab-matriks",
                "direktori pengampu pelajaran",
            ),
            ("Info murid", "info-murid", "siswa"),
            ("Data murid", "murid", "siswa"),
            ("Presensi kelas", "presensi", "kehadiran absensi"),
            ("Jurnal mengajar", "jurnal", "kelas"),
            ("Perkembangan murid", "karakter", "siswa"),
            ("Klinik pembelajaran", "klinik", "pendampingan"),
        ],
    ),
    Bagian(
        "Perangkat dan penilaian",
        &[
            ("Buku kerja guru", "buku-kerja", "perangkat"),
            ("E-Rapor dan leger nilai", "rapor", "raport penilaian"),
            ("Asesmen dan bank soal", "asesmen", "ujian cbt"),
            ("Struktur dan KKTP", "struktur", "kriteria"),
            (
                "Kokurikuler dan Panca Cinta",
                "kokurikuler",
                "projek karakter",
            ),
            ("Program unggulan", "unggulan", "khusus"),
        ],
    ),
    Bagian(
        "Kurikulum madrasah",
        &[
            ("Dokumen kurikulum (KOM)", "kom", "operasional madrasah"),
            ("Ringkasan buku", "buku-kurikulum", "program"),
            ("Program kurikulum", "program", "rencana"),
            ("Kalender madrasah", "kalender", "akademik agenda"),
            ("Layanan akademik", "layanan", "informasi"),
            (
                "Monitoring program",
                "program-kurikulum",
                "pemantauan evaluasi",
            ),
            ("Administrasi buku", "buku-admin", "pengaturan"),
            ("Studio kurikulum", "kurikulum", "peninjau"),
            ("Admin kurikulum", "admin", "monitoring pengaturan"),
            ("Beranda akademik", "index", "utama"),
        ],
    ),
];

fn cocok(nama: &str, kata: &str, q: &str) -> bool {
    let judul = nama.to_lowercase();
    q.split_whitespace()
        .all(|k| judul.contains(k) || kata.contains(k))
}

fn alamat(slug: &str) -> String {
    if let Some(h) = akademik(slug).or_else(|| jadwal(slug)) {
        return h.jalur();
    }
    if slug == "jadwal.html#tab-matriks" {
        format!("/{slug}")
    } else {
        format!("/{slug}.html")
    }
}

// Ikuti rute Rust hanya bila edisi yang dipasang sudah memuat modul jadwal.
fn jadwal(slug: &str) -> Option<Halaman> {
    let halaman = Halaman::dari(match slug {
        "jadwal" => "/kurikulum/jadwal/",
        "jadwal.html#tab-matriks" => "/kurikulum/matriks/",
        _ => return None,
    });
    (halaman != Halaman::TidakAda).then_some(halaman)
}

fn akademik(slug: &str) -> Option<Halaman> {
    match slug {
        "murid" => Some(Halaman::Murid),
        "presensi" => Some(Halaman::Presensi),
        "asesmen" => Some(Halaman::Asesmen),
        "rapor" => Some(Halaman::Rapor),
        _ => None,
    }
}

fn tampak(slug: &str, pengelola: bool) -> bool {
    pengelola || !PENGELOLA.contains(&slug)
}

pub fn direktori() -> impl IntoView {
    let sesi = expect_context::<Sinyal>();
    let pengelola = Memo::new(move |_| {
        sesi.with(|s| {
            let u = &s["user"];
            u["must_change"] == false
                && ["admin", "wakakur", "kepala"].contains(&u["role"].as_str().unwrap_or_default())
        })
    });
    let cari = NodeRef::<html::Input>::new();
    let buka = RwSignal::new(false);
    let kueri = RwSignal::new(String::new());
    let tombol = window_event_listener(ev::keydown, move |e| {
        if e.key().eq_ignore_ascii_case("k") && (e.ctrl_key() || e.meta_key()) {
            e.prevent_default();
            buka.set(true);
            if let Some(el) = cari.get_untracked() {
                let _ = el.focus();
                el.select();
            }
        }
    });
    on_cleanup(move || tombol.remove());
    let tampil = move || buka.get() || !kueri.get().is_empty();
    view! {
        <section class="layanan" id="layanan" aria-label="Layanan akademik"
            on:keydown=move |e| if e.key()=="Escape" {kueri.set(String::new());buka.set(false);}>
            <div class="lay-head">
                <button aria-expanded=move || tampil().to_string() aria-controls="lay-daftar"
                    on:click=move |_| {let tutup = tampil(); kueri.set(String::new());buka.set(!tutup);}>
                    {ikon("grid")}"Layanan akademik"{ikon("down")}
                </button>
                <div class="lay-cepat">
                    <a href=alamat("jadwal")>"Jadwal"</a>
                    <a href=Halaman::Presensi.jalur()>"Presensi"</a>
                    <a href=Halaman::Rapor.jalur()>"E-Rapor"</a>
                </div>
                <label>{ikon("search")}
                    <input node_ref=cari type="search" aria-label="Cari layanan akademik" aria-keyshortcuts="Control+k Meta+k"
                        placeholder="Cari layanan…" maxlength="80" prop:value=move || kueri.get()
                        on:input=move |e| {kueri.set(event_target_value(&e));buka.set(true);}/>
                    <kbd>"Ctrl K"</kbd>
                </label>
            </div>
            <div hidden=move || !tampil() id="lay-daftar">
                <p>"Data murid, presensi, asesmen, dan rapor memerlukan akun Ruang tim dan hak akses kelas. Layanan bertanda Login portal tetap memakai akun portal asal."</p>
                <div class="lay-isi">
                    {move || {
                        let q=kueri.get().to_lowercase();
                        let kelola=pengelola.get();
                        let grup = BAGIAN.iter().filter_map(|Bagian(judul, isi)|{
                            let tautan = isi.iter().filter(|(n,s,k)| tampak(s,kelola) && cocok(n,k,&q)).map(|(n,s,_)|view!{
                                <a href=alamat(s)><span>{*n}
                                {akademik(s).map(|_|view!{<small>{ikon("lock")}"Ruang tim"</small>})}
                                {MASUK.contains(s).then(||view!{<small>{ikon("lock")}"Login portal"</small>})}</span>{ikon("right")}</a>
                            }).collect::<Vec<_>>();
                            (!tautan.is_empty()).then(||view!{<div><h3>{*judul}</h3>{tautan}</div>})
                        }).collect::<Vec<_>>();
                        if grup.is_empty(){
                            view!{<p role="status">"Layanan tidak ditemukan. Coba kata lain."</p>}.into_any()
                        } else {grup.into_any()}
                    }}
                </div>
            </div>
        </section>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn direktori_hanya_membuka_halaman() {
        let mut rute = std::collections::HashSet::new();
        for Bagian(_, isi) in BAGIAN {
            for (_, slug, _) in *isi {
                let url = alamat(slug);
                if let Some(halaman) = akademik(slug).or_else(|| jadwal(slug)) {
                    assert_eq!(Halaman::dari(&url), halaman);
                } else {
                    assert!(url.starts_with('/') && !url[1..].contains('/'));
                    assert!(url.contains(".html") && !url.contains('?'));
                }
                assert!(rute.insert(url));
            }
        }
        for khusus in MASUK.iter().chain(&PENGELOLA) {
            assert!(rute.contains(&alamat(khusus)));
        }
        for khusus in PENGELOLA {
            assert!(!tampak(khusus, false) && tampak(khusus, true));
        }
        assert!(tampak("jadwal", false));
        for slug in ["murid", "presensi", "asesmen", "rapor"] {
            assert!(rute.contains(&format!("/kurikulum/{slug}/")));
        }
        assert!(cocok("Jadwal mengajar", "kbm kelas guru", "jadwal guru"));
    }
}
