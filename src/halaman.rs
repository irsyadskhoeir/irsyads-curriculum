use crate::{
    api::{self, baris, param, teks},
    cari,
    data::{self, Bagian, BukuSop, Dokumen, Isi, Jenis, Kalender, Kegiatan, Langkah, Sop, Status},
    muat::{muat, Muatan},
    visual::{ikon, kepala},
    Halaman,
};
use leptos::prelude::*;
use leptos::{ev, html};
pub(crate) fn tampil(h: &Halaman) -> AnyView {
    match h {
        Halaman::Beranda => beranda().into_any(),
        Halaman::Sunting => {
            view! {<section class="penyunting"><crate::sunting::Sunting/></section>}.into_any()
        }
        Halaman::Kalender => kalender().into_any(),
        Halaman::Sop => daftar_sop().into_any(),
        Halaman::Dokumen(k) => dokumen(k).into_any(),
        Halaman::Pustaka => pustaka().into_any(),
        Halaman::Wakakur => crate::profil::halaman(),
        Halaman::Tim => crate::tim::ruang(),
        Halaman::Ajuan => crate::ajuan::halaman(),
        Halaman::Ttd => crate::ttd::ruang(),
        Halaman::Cek => crate::ttd::cek(),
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
fn belum<T>(muatan: &Muatan<T>) -> AnyView {
    match muatan {
        Muatan::Gagal => view! { <p class="kabar" role="alert">"Isi belum bisa dimuat. Periksa sambungan internet, lalu muat ulang halaman."</p> }.into_any(),
        _ => view! { <p class="kabar" role="status">"Memuat…"</p> }.into_any(),
    }
}

pub(crate) fn hari_ini() -> String {
    let kini = js_sys::Date::new_0();
    format!(
        "{:04}-{:02}-{:02}",
        kini.get_full_year(),
        kini.get_month() + 1,
        kini.get_date()
    )
}

fn tanda(s: Status) -> impl IntoView {
    view! { <span class=s.kelas()>{s.label()}</span> }
}
fn beranda() -> impl IntoView {
    let agenda = agenda_terbaru();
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
            <div class="panorama" aria-hidden="true">
                <div class="awan"></div>
                <div class="rasi"><i></i><i></i><i></i><i></i><i></i></div>
                <img class="maskot" src="/kurikulum/seni/burung-hantu.webp" alt="" width="720" height="658" fetchpriority="high"/>
            </div>
            <div class="heroisi">
                <div class="label">
                    <span class="pendek" />
                    "MA ICN · PURWAKARTA"
                </div>
                <h1>"Ruang "<em>"Kurikulum"</em></h1>
                <p>"Cari prosedur sesuai kejadian, lihat agenda akademik, dan pantau program madrasah."</p>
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
            <span class="tahun">"TAHUN PELAJARAN " <b>{move||agenda.with(|k|k.tahun.clone())}</b></span>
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
                                <img class="ilustrasi" src=format!("/kurikulum/seni/{i}.svg") alt="" width="96" height="78"/>
                                {ikon("up")}
                            </div>
                            <strong>{n}</strong>
                            <span>{s}</span>
                        </a>
                    }
                })}
        </div>
        {move||agenda_depan(agenda)}
    }
}
fn agenda_terbaru() -> Memo<Kalender> {
    let sumber = muat::<Kalender>("kalender.json".into());
    Memo::new(move |_| match sumber.get() {
        Muatan::Ada(k) => k,
        _ => Kalender::baca(include_str!("../content/kalender.json")).expect("salinan kalender"),
    })
}
fn agenda_depan(agenda: Memo<Kalender>) -> impl IntoView {
    let k = agenda.get();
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

    view! {
        <div class="sorotan">
        <div><div class="baris">
            <h2>{if lewat { "Agenda terakhir" } else { "Agenda terdekat" }}</h2>
            <a href=Halaman::Kalender.jalur()>"Lihat kalender"{ikon("right")}</a>
        </div>
        <section class="panel agenda">
            {tanda(k.status)}{tampil.into_iter().map(kegiatan).collect_view()}
        </section>
        </div>
        {crate::profil::kartu()}
        </div>
    }
}
fn kegiatan(e: Kegiatan) -> impl IntoView {
    view! {
        <article class="acara">
            <strong>{data::rentang(&e.mulai, &e.selesai)}</strong>
            <div>
                <b>{e.judul}</b>
                <small>{e.jenis.label()}" · "{e.kepastian.label()}{(!e.catatan.is_empty()).then(||format!(" · {}",e.catatan))}</small>
            </div>
        </article>
    }
}
fn kalender() -> impl IntoView {
    let terbaru = agenda_terbaru();
    let lama = RwSignal::new(false);
    let jenis = RwSignal::new(None::<Jenis>);
    let bulan = RwSignal::new(String::new());
    let render = move |k: Kalender| {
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
            {(k.status==Status::Usulan).then(||view!{<p class="kabar">"Jadwal masih berupa usulan. Tunggu surat resmi madrasah sebelum mengatur perjalanan."</p>})}
            <div class="filter">
            <button aria-pressed=move||lama.get().to_string() on:click=move|_|lama.update(|v|*v= !*v)>"Tampilkan yang sudah lewat"</button>
                <select aria-label="Bulan" on:change=move |e| bulan.set(event_target_value(&e))>
                    <option value="">"Semua bulan"</option>
                    {labels.into_iter().map(|t| view! { <option>{t}</option> }).collect_view()}
                </select>
                {pilih(None, "Semua")}
                {Jenis::SEMUA.map(|j| pilih(Some(j), j.label()))}
            </div>
            {move || {
                let mut grup: Vec<(String, Vec<Kegiatan>)> = vec![];
                let (b, j) = (bulan.get(), jenis.get());let kini=hari_ini();
                for e in semua.get_value().into_iter().filter(|e| j.is_none_or(|t| t == e.jenis)) {
                    if !lama.get() && e.selesai<kini{continue}let judul = data::bulan(&e.mulai);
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
    };
    move || render(terbaru.get())
}
fn daftar_sop() -> impl IntoView {
    let muatan = muat::<BukuSop>("sop.json".into());
    let sesi = expect_context::<api::Sinyal>();
    let q = RwSignal::new(param("q").chars().take(120).collect::<String>());
    let kategori = RwSignal::new(String::new());
    let render = move |mut buku: BukuSop| {
        if sesi.with(|s| s["user"]["must_change"] == false) {
            buku.dokumen.push(cari::lampiran());
        }
        let mut kategori_list = buku.dokumen.iter().map(bidang).collect::<Vec<_>>();
        kategori_list.sort();
        kategori_list.dedup();
        let docs = StoredValue::new(buku.dokumen);
        view! {
            {kepala(
                &buku.versi,
                "Cari SOP",
                "Ketik kejadian, kode SOP, atau nomor formulir. Pilih hasil untuk melihat langkah kerja.",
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
                                        <h3>{d.judul.clone()}</h3>
                                        <p>{cari::ringkasan(&d)}</p>
                                    </a>
                                }
                            })
                            .collect_view()}
                    </div>
                }
            }}
        }
    };
    move || {
        render(if let Muatan::Ada(b) = muatan.get() {
            b
        } else {
            data::sop()
        })
    }
}
fn bidang(d: &Sop) -> String {
    d.bab.clone()
}
fn dokumen(kode: &str) -> AnyView {
    if kode == "r36a-47" {
        return view!{<div class="judul"><h1>"Semester Pendek"</h1><p>"Lampiran internal R36a · Usulan"</p></div>{api::privat(lampiran_sop)}}.into_any();
    }
    let sesi = expect_context::<api::Sinyal>();
    let terkait = kode
        .strip_prefix("sop-kur-")
        .and_then(|n| n.parse::<usize>().ok())
        .is_some_and(|i| (1..=46).contains(&i));
    view!{<HalamanDokumen kode=kode.to_owned()/>{move|| (terkait&&sesi.with(|s|s["user"]["must_change"]==false)).then(||view!{<details class="panel"><summary>"Bahan tim dan formulir R36a · Usulan"</summary>{lampiran_sop()}</details>})}}.into_any()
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
    view! { <section class="panel bagian">{(!b.judul.is_empty()).then(|| view! { <h2>{b.judul}</h2> })}{isi}{tabel}</section> }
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
        <a class="balik" href=format!("/kurikulum/sop/?q={}",js_sys::encode_uri_component(&param("q")).as_string().unwrap_or_default())>{ikon("left")}"Hasil pencarian"</a>
        <div class="judul">{kepala}</div>
        {move || match isi.get() {
            Muatan::Ada(d) => {
                let alur = (!d.langkah.is_empty()).then(|| view! {
                    <section class="panel bagian"><h2>"Alur prosedur"</h2><ol class="alurbaru">{d.langkah.into_iter().enumerate().map(langkah).collect_view()}</ol></section>
                });
                view! { {alur}{d.bagian.into_iter().map(bagian).collect_view()} }.into_any()
            }
            Muatan::Gagal => view! { <p class="kabar" role="alert">"Dokumen "{kode.to_uppercase()}" tidak ditemukan atau belum bisa dimuat."</p> }.into_any(),
            lain @ Muatan::Menunggu => belum(&lain),
        }}
    }
}

fn lampiran_sop() -> AnyView {
    let Halaman::Dokumen(k) = Halaman::dari(&window().location().pathname().unwrap_or_default())
    else {
        return ().into_any();
    };
    let id = k
        .trim_start_matches("sop-kur-")
        .trim_start_matches("r36a-")
        .parse::<usize>()
        .unwrap_or_default();
    let val = api::ambil("api/media/sop.json");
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
        <a class="garis" target="_blank" rel="noopener" href=format!("/kurikulum/api/media/{file}")>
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
    let items = api::ambil("api/media/sop.json");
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
