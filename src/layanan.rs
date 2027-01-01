//! Navigasi ke halaman resmi. Sesi dan data tetap dikelola oleh layanan asal.
use crate::visual::ikon;
use leptos::{ev, html, prelude::*};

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
            ("Presensi dan jurnal", "presensi", "kehadiran absensi"),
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
    if slug == "jadwal.html#tab-matriks" {
        format!("/{slug}")
    } else {
        format!("/{slug}.html")
    }
}

pub fn direktori() -> impl IntoView {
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
                    <a href="/jadwal.html">"Jadwal"</a>
                    <a href="/presensi.html">"Presensi"</a>
                    <a href="/rapor.html">"E-Rapor"</a>
                </div>
                <label>{ikon("search")}
                    <input node_ref=cari type="search" aria-label="Cari layanan akademik" aria-keyshortcuts="Control+k Meta+k"
                        placeholder="Cari layanan…" maxlength="80" prop:value=move || kueri.get()
                        on:input=move |e| {kueri.set(event_target_value(&e));buka.set(true);}/>
                    <kbd>"Ctrl K"</kbd>
                </label>
            </div>
            <div hidden=move || !tampil() id="lay-daftar">
                <p>"Layanan ini dibuka di portal akademik. Gunakan akun portal untuk halaman yang memerlukan login."</p>
                <div class="lay-isi">
                    {move || {
                        let q=kueri.get().to_lowercase();
                        let grup = BAGIAN.iter().filter_map(|Bagian(judul, isi)|{
                            let tautan = isi.iter().filter(|(n,_,k)| cocok(n,k,&q)).map(|(n,s,_)|view!{
                                <a href=alamat(s)>{*n}{ikon("right")}</a>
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
                assert!(url.starts_with('/') && !url[1..].contains('/'));
                assert!(url.contains(".html") && !url.contains('?'));
                assert!(rute.insert(url));
            }
        }
        assert!(cocok("Jadwal mengajar", "kbm kelas guru", "jadwal guru"));
    }
}
