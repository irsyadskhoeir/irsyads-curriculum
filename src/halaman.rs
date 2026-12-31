use crate::{
    api::{self, baris, param, teks},
    cari,
    data::{self, Jenis, Kegiatan, Sop, Status},
    visual::{ikon, kepala},
    Halaman,
};
use leptos::prelude::*;
use leptos::{ev, html};
pub(crate) fn tampil(h: &Halaman) -> AnyView {
    match h {
        Halaman::Beranda => beranda().into_any(),
        Halaman::Kalender => kalender().into_any(),
        Halaman::Sop => daftar_sop().into_any(),
        Halaman::Dokumen(k) => dokumen(k).into_any(),
        Halaman::Pustaka => pustaka().into_any(),
        Halaman::Tim => crate::tim::ruang(),
        Halaman::Paparan => {
            view! { <div class="panggung">{api::privat(crate::presentasi::ruang)}</div> }.into_any()
        }
        Halaman::TidakAda => view! {
            <h1>"Halaman tidak ditemukan"</h1>
            <a class="btn" href=Halaman::Beranda.jalur()>
                "Ke beranda"
            </a>
        }
        .into_any(),
    }
}
fn tanda(s: Status) -> impl IntoView {
    view! { <span class=s.kelas()>{s.label()}</span> }
}
#[expect(
    clippy::too_many_lines,
    reason = "Satu templat Leptos dengan setiap elemen dan atribut pada baris terpisah"
)]
fn beranda() -> impl IntoView {
    let k = data::kalender();
    let mut waktu = js_sys::Date::now() + 25_200_000.;
    if !waktu.is_finite() {
        waktu = 0.;
    }
    let kini = js_sys::Date::new(&waktu.into())
        .to_iso_string()
        .as_string()
        .unwrap_or_default();
    let hari = kini.get(..10).unwrap_or_default();
    let baru = k
        .kegiatan
        .iter()
        .filter(|e| e.selesai.as_str() >= hari)
        .take(3)
        .cloned()
        .collect::<Vec<_>>();
    let lewat = baru.is_empty();
    let tampil = if lewat {
        k.kegiatan.into_iter().rev().take(3).collect()
    } else {
        baru
    };
    let pintu = [
        (
            "calendar",
            "Kalender akademik",
            "Agenda dan tanggal penting",
            Halaman::Kalender,
        ),
        (
            "sop",
            "Pencarian SOP",
            "Prosedur sesuai kejadian",
            Halaman::Sop,
        ),
        ("book", "Pustaka", "Buku dan formulir", Halaman::Pustaka),
        (
            "meet",
            "Rapat kerja",
            "Paparan dan hasil rapat",
            Halaman::Paparan,
        ),
    ];
    let cari = NodeRef::<html::Input>::new();
    let tombol = window_event_listener(ev::keydown, move |e| {
        if e.key() == "/"
            && !e.ctrl_key()
            && !e.meta_key()
            && document()
                .active_element()
                .is_none_or(|x| x.tag_name() != "INPUT")
        {
            e.prevent_default();
            if let Some(el) = cari.get() {
                let _ = el.focus();
            }
        }
    });
    on_cleanup(move || tombol.remove());
    view! {
        <section class="hero">
            <div class="heroisi">
                <div class="label">
                    <span class="pendek" />
                    "MA ICN PURWAKARTA"
                </div>
                <h1>"Ruang "<em>"Kurikulum"</em></h1>
                <p>"Temukan prosedur, jadwal akademik, dan panduan kerja madrasah dalam satu tempat."</p>
                <form class="pencarian" role="search" action=Halaman::Sop.jalur()>
                    {ikon("search")}
                    <input
                        name="q"
                        maxlength="120"
                        type="search"
                        node_ref=cari
                        aria-label="Cari SOP berdasarkan kejadian"
                        placeholder="Cari SOP atau ketik kejadian…"
                    />
                    <kbd>"/"</kbd>
                    <button aria-label="Cari SOP">{ikon("right")}</button>
                </form>
                <div class="contoh">
                    <span>"Coba cari"</span>
                    {["Kelas kosong", "Guru izin", "CBT terputus"]
                        .map(|s| {
                            view! { <a href=format!("/kurikulum/sop/?q={}", s.replace(' ', "+"))>{s}</a> }
                        })}
                </div>
            </div>
            <span class="tahun">"TAHUN PELAJARAN " <b>{k.tahun}</b></span>
        </section>
        <div class="baris">
            <h2>"Akses cepat"</h2>
            <a href=Halaman::Tim.jalur()>"Ruang tim"{ikon("right")}</a>
        </div>
        <div class="pintu">
            {pintu
                .map(|(i, n, s, h)| {
                    view! {
                        <a href=h.jalur() class=format!("pintuitem {i}")>
                            <div class="sejajar">
                                <span class="simbol">{ikon(i)}</span>
                                {ikon("up")}
                            </div>
                            <strong>{n}</strong>
                            <span>{s}</span>
                        </a>
                    }
                })}
        </div>
        <div class="baris">
            <h2>{if lewat { "Agenda terakhir" } else { "Agenda terdekat" }}</h2>
            <a href=Halaman::Kalender.jalur()>"Lihat kalender"{ikon("right")}</a>
        </div>
        <section class="panel agenda">
            {tanda(k.status)}{tampil.into_iter().map(kegiatan).collect_view()}
        </section>
    }
}
fn kegiatan(e: Kegiatan) -> impl IntoView {
    view! {
        <article class="acara">
            <strong>{data::rentang(&e.mulai, &e.selesai)}</strong>
            <div>
                <b>{e.judul}</b>
                <small>{e.jenis.label()}" · "{e.catatan}</small>
            </div>
        </article>
    }
}
fn kalender() -> impl IntoView {
    let k = data::kalender();
    let jenis = RwSignal::new(None::<Jenis>);
    let bulan = RwSignal::new(String::new());
    let semua = StoredValue::new(k.kegiatan);
    let mut labels = semua
        .get_value()
        .iter()
        .map(|e| data::bulan(&e.mulai))
        .collect::<Vec<_>>();
    labels.dedup();
    let pilih = move |v: Option<Jenis>, n: &'static str| {
        view! {
            <button aria-pressed=move || (jenis.get() == v).to_string() on:click=move |_| jenis.set(v)>
                {n}
            </button>
        }
    };
    view! {
        {kepala(
            "Agenda madrasah",
            "Kalender akademik",
            &format!("Tahun pelajaran {} · {} · {}", k.tahun, k.versi, k.sumber),
        )}
        {tanda(k.status)}
        <div class="filter">
            <select aria-label="Bulan" on:change=move |e| bulan.set(event_target_value(&e))>
                <option value="">"Semua bulan"</option>
                {labels.into_iter().map(|t| view! { <option>{t}</option> }).collect_view()}
            </select>
            {pilih(None, "Semua")}
            {Jenis::SEMUA.map(|j| pilih(Some(j), j.label()))}
        </div>
        {move || {
            let mut grup: Vec<(String, Vec<Kegiatan>)> = vec![];
            let (b, j) = (bulan.get(), jenis.get());
            for e in semua.get_value().into_iter().filter(|e| j.is_none_or(|t| t == e.jenis)) {
                let judul = data::bulan(&e.mulai);
                if !b.is_empty() && b != judul {
                    continue;
                }
                if grup.last().is_none_or(|x| x.0 != judul) {
                    grup.push((judul, vec![]));
                }
                if let Some(x) = grup.last_mut() {
                    x.1.push(e);
                }
            }
            if grup.is_empty() {
                return view! { <p class="panel">"Tidak ada agenda untuk pilihan ini."</p> }.into_any();
            }
            grup.into_iter()
                .map(|(nama, list)| {
                    view! {
                        <section class="panel agenda">
                            <h2>{nama}</h2>
                            {list.into_iter().map(kegiatan).collect_view()}
                        </section>
                    }
                })
                .collect_view()
                .into_any()
        }}
    }
}
fn daftar_sop() -> impl IntoView {
    let buku = data::sop();
    let q = RwSignal::new(param("q").chars().take(120).collect::<String>());
    let kategori = RwSignal::new(String::new());
    let mut kategori_list = buku.dokumen.iter().map(bidang).collect::<Vec<_>>();
    kategori_list.sort();
    kategori_list.dedup();
    let docs = StoredValue::new(buku.dokumen);
    view! {
        {kepala(
            "Buku III · R36a",
            "Cari SOP",
            "Ketik kejadian, kode SOP, atau nomor formulir. Masuk untuk melihat langkah kerja dan bukti yang diperlukan.",
        )}
        {tanda(buku.status)}
        <div class="filter">
            <div class="pencarian">
                {ikon("search")}
                <input
                    type="search"
                    prop:value=move || q.get()
                    on:input=move |e| q.set(event_target_value(&e))
                    aria-label="Cari kejadian"
                    placeholder="Misalnya, kelas kosong"
                    maxlength="120"
                />
            </div>
            <select
                aria-label="Bidang SOP"
                prop:value=move || kategori.get()
                on:change=move |e| kategori.set(event_target_value(&e))
            >
                <option value="">"Semua bidang"</option>
                {kategori_list.into_iter().map(|k| view! { <option>{k}</option> }).collect_view()}
            </select>
            <button on:click=move |_| {
                q.set(String::new());
                kategori.set(String::new());
            }>"Atur ulang"</button>
        </div>
        {move || {
            let (c, k) = (q.get(), kategori.get());
            let res = docs
                .with_value(|d| cari::cocok(d, &c))
                .into_iter()
                .filter(|s| k.is_empty() || bidang(s) == k)
                .collect::<Vec<_>>();
            let count = res.len();
            let enc = js_sys::encode_uri_component(&c).as_string().unwrap_or_default();
            view! {
                <p role="status" class="hasil">
                    {if count == 0 {
                        "Belum ada SOP yang cocok. Coba kata lain atau hapus filter.".into()
                    } else {
                        format!("{count} prosedur ditemukan")
                    }}
                </p>
                <div class="duo">
                    {res
                        .into_iter()
                        .map(|d| {
                            let link = format!("{}?q={enc}", Halaman::Dokumen(d.kode.clone()).jalur());
                            view! {
                                <a class="panel hasilitem" href=link>
                                    <small>{d.kode.to_uppercase()}"  ·  "{bidang(&d)}{ikon("up")}</small>
                                    <h3>{d.judul}</h3>
                                    <p>{d.ringkasan}</p>
                                </a>
                            }
                        })
                        .collect_view()}
                </div>
            }
        }}
    }
}
fn bidang(d: &Sop) -> String {
    d.bagian
        .first()
        .and_then(|x| x.isi.first())
        .cloned()
        .unwrap_or_default()
}
fn dokumen(kode: &str) -> impl IntoView {
    let q = js_sys::encode_uri_component(&param("q"))
        .as_string()
        .unwrap_or_default();
    data::sop().dokumen.into_iter().find(|d|d.kode==kode).map(|d|view! {
        <a class="balik" href=format!("/kurikulum/sop/?q={q}")>
            {ikon("left")}
            "Hasil pencarian"
        </a>
        {kepala(&format!("{} · {}", kode.to_uppercase(), bidang(&d)), &d.judul, &d.ringkasan)}
        {tanda(d.status)}
        {d.bagian.iter().skip(1).map(|b| view! { <p>{b.isi.join(" · ")}</p> }).collect_view()}
        {api::privat(langkah)}
    })
}
fn langkah() -> AnyView {
    let Halaman::Dokumen(k) = Halaman::dari(&window().location().pathname().unwrap_or_default())
    else {
        return ().into_any();
    };
    let id = k
        .trim_start_matches("sop-")
        .parse::<usize>()
        .unwrap_or_default();
    let val = api::ambil("media/sop.json");
    let query = param("q").to_lowercase();
    view! {
        {move || {
            let full = val.get();
            let Some(item) = baris(&full["items"]).into_iter().find(|i| i["id"] == id) else {
                return view! {
                    <p>
                        {full["error"]
                            .as_str()
                            .unwrap_or(
                                if full.is_null() { "Memuat langkah…" } else { "Lampiran belum tersedia." },
                            )
                            .to_owned()}
                    </p>
                }
                    .into_any()
            };
            let variant = baris(&full["varian"])
                .into_iter()
                .filter(|x| x[0] == id)
                .map(|v| {
                    let tags = teks(&v[3]);
                    let mut score = query
                        .split_whitespace()
                        .filter(|q| tags.split_whitespace().any(|w| w == *q))
                        .count();
                    if id == 21
                        && ["pingsan", "kejang", "cedera", "gawat", "sesak", "tidak sadar", "sakit mendadak"]
                            .iter()
                            .any(|q| query.contains(q))
                    {
                        score = 100;
                    }
                    (score, v)
                })
                .filter(|v| v.0 > 0)
                .max_by_key(|v| v.0);
            let action = variant.map_or_else(|| teks(&item["action"]), |v| teks(&v.1[4]));
            view! {
                <div class="panel call">
                    <small>"TINDAKAN AWAL"</small>
                    <h3>{action}</h3>
                    <p>"Penanggung jawab · "{teks(&item["owner"])}</p>
                    {baris(&item["forms"])
                        .iter()
                        .map(|v| unduh(&format!("{}.pdf", teks(v)), &teks(v)))
                        .collect_view()}
                </div>
                <div class="baris">
                    <h2>"Langkah kerja"</h2>
                    <button
                        class="garis"
                        on:click=move |_| {
                            let _ = window().print();
                        }
                    >
                        "Cetak"
                    </button>
                </div>
                <ol class="panel langkah">
                    {baris(&item["steps"])
                        .into_iter()
                        .map(|r| {
                            view! {
                                <li>
                                    <b>{teks(&r[1])}</b>
                                    <p>{teks(&r[2])}" · "{teks(&r[3])}</p>
                                    <small>"Bukti · "{teks(&r[4])}</small>
                                </li>
                            }
                        })
                        .collect_view()}
                </ol>
                <p>{teks(&item["note"])}</p>
            }
                .into_any()
        }}
    }.into_any()
}
pub fn unduh(file: &str, name: &str) -> impl IntoView {
    view! {
        <a class="garis" target="_blank" rel="noopener" href=format!("/kurikulum/media/{file}")>
            {ikon("download")}
            {name.to_owned()}
        </a>
    }
}
fn pustaka() -> impl IntoView {
    let sesi = expect_context::<api::Sinyal>();
    let buku = [
        "Pedoman kurikulum",
        "Program, kalender dan anggaran",
        "Standar operasional prosedur",
        "Instrumen dan formulir",
        "Program akademik khusus",
        "SDM dan beban kerja",
    ];
    view! {
        {kepala(
            "Koleksi madrasah · R36a",
            "Pustaka kurikulum",
            "Enam buku pedoman dan 31 formulir untuk ditinjau oleh tim. Semua naskah masih berupa usulan.",
        )}
        {api::privat(lampiran)}
        <div class="tiga">
            {buku
                .into_iter()
                .enumerate()
                .map(|(i, n)| {
                    view! {
                        <section class=format!("panel jilid j{i}")>
                            <div class="sampul">
                                {ikon("book")}<strong>{["I", "II", "III", "IV", "V", "VI"][i]}</strong>
                            </div>
                            <div>
                                <small>{format!("BUKU {:02}", i + 1)}</small>
                                <h3>{n}</h3>
                                {move || {
                                    if sesi.with(|s| s["user"]["must_change"] == false) {
                                        unduh(&format!("buku-{}.pdf", i + 1), "Baca PDF").into_any()
                                    } else {
                                        view! { <small>{ikon("lock")}" Akses tim"</small> }.into_any()
                                    }
                                }}
                            </div>
                        </section>
                    }
                })
                .collect_view()}
        </div>
        {move || sesi.with(|s| s["user"]["must_change"] == false).then(formulir)}
    }
}
fn lampiran() -> AnyView {
    view! {
        <div class="filter">
            {unduh("buku.pdf", "Buku digital")}{unduh("cetak.pdf", "Cetak A4")}
            {unduh("prosedur.pdf", "Buku III–IV")}{unduh("formulir.zip", "Semua formulir")}
            {unduh("audit.pdf", "Catatan audit")}{unduh("paparan.pdf", "Paparan PDF")}
        </div>
    }
    .into_any()
}
fn formulir() -> AnyView {
    let items = api::ambil("media/sop.json");
    view! {
        <div class="baris">
            <h2>"Formulir"</h2>
        </div>
        <div class="duo">
            {move || {
                items
                    .with(|v| {
                        v["forms"]
                            .as_object()
                            .map(|o| {
                                o
                                    .iter()
                                    .map(|(k, r)| unduh(
                                        &format!("{k}.pdf"),
                                        &format!("{k} · {}", teks(&r[1])),
                                    ))
                                    .collect_view()
                            })
                    })
            }}
        </div>
    }
    .into_any()
}
