//! Pustaka digital. Halaman ini hanya katalog: isi buku dibuka lewat Google Drive
//! setelah server memeriksa sesi dan izin.
use crate::{
    api::{self, baris, teks, Sinyal},
    tim::{peran, Aksi},
    visual::ikon,
    Halaman,
};
use leptos::{ev, prelude::*, task::spawn_local};
use serde_json::{json, Value};
use std::fmt::Write;
use wasm_bindgen::JsCast;

const PERAN: [&str; 5] = ["kepala", "wakakur", "koordinator", "guru", "admin"];
const GABUNGAN: &str = "gabungan";
const MITRA: &str = "MA Insan Cendekia Nusantara";
const TAHUN: &str = "2026/2027";
const EDISI: &str = "R37";
const TERPADU: &str = "Buku Terpadu I–VI";
const HAL_TERPADU: u16 = 208;

struct Buku {
    kunci: &'static str,
    romawi: &'static str,
    /// Judul pendek untuk punggung dan sampul.
    judul: &'static str,
    nama: &'static str,
    hal: u16,
    uraian: &'static str,
    rumpun: usize,
}
const RUMPUN: [&str; 4] = [
    "Semua buku",
    "Pedoman dan program",
    "Prosedur dan instrumen",
    "Akademik dan SDM",
];
const BUKU: [Buku; 6] = [
    Buku {
        kunci: "1",
        romawi: "I",
        judul: "Pedoman Kurikulum",
        nama: "Pedoman Kurikulum",
        hal: 64,
        uraian: "Landasan, arah, dan struktur kurikulum madrasah.",
        rumpun: 1,
    },
    Buku {
        kunci: "2",
        romawi: "II",
        judul: "Program, Kalender, dan Anggaran",
        nama: "Program, Kalender, dan Anggaran",
        hal: 32,
        uraian: "Rencana program, agenda, dan pembiayaan bidang kurikulum.",
        rumpun: 1,
    },
    Buku {
        kunci: "3",
        romawi: "III",
        judul: "Standar Operasional Prosedur",
        nama: "Standar Operasional Prosedur",
        hal: 54,
        uraian: "Urutan kerja, pelaksana, dan bukti setiap layanan kurikulum.",
        rumpun: 2,
    },
    Buku {
        kunci: "4",
        romawi: "IV",
        judul: "Instrumen dan Formulir",
        nama: "Instrumen dan Formulir",
        hal: 35,
        uraian: "Perangkat pemantauan, penilaian, dan pencatatan.",
        rumpun: 2,
    },
    Buku {
        kunci: "5",
        romawi: "V",
        judul: "Program Akademik Khusus",
        nama: "Program Akademik Unggulan dan Khusus",
        hal: 13,
        uraian: "Rancangan program unggulan dan pendampingan akademik.",
        rumpun: 3,
    },
    Buku {
        kunci: "6",
        romawi: "VI",
        judul: "SDM dan Beban Kerja",
        nama: "SDM dan Beban Kerja Guru",
        hal: 13,
        uraian: "Pembagian tugas dan pengembangan pendidik.",
        rumpun: 3,
    },
];

/// Keadaan akses satu buku bagi pengunjung saat ini.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Keadaan {
    Memeriksa,
    Tamu,
    TanpaIzin,
    BelumSiap,
    Siap,
    Gagal,
}
impl Keadaan {
    fn dari(sesi: &Value, katalog: &Value, kunci: &str) -> Self {
        if sesi.is_null() {
            return Self::Memeriksa;
        }
        if sesi["user"]["must_change"] != false {
            return Self::Tamu;
        }
        let b = &katalog["buku"][kunci];
        match (b["boleh"].as_bool(), b["siap"].as_bool()) {
            (Some(true), Some(true)) => Self::Siap,
            (Some(true), _) => Self::BelumSiap,
            (Some(false), _) => Self::TanpaIzin,
            _ if katalog.is_null() => Self::Memeriksa,
            _ => Self::Gagal,
        }
    }
    fn label(self) -> &'static str {
        match self {
            Self::Memeriksa => "Memeriksa akses",
            Self::Tamu => "Terkunci untuk umum",
            Self::TanpaIzin => "Belum ada izin",
            Self::BelumSiap => "Akses belum tersedia",
            Self::Siap => "Anda berizin, dibuka di Google Drive",
            Self::Gagal => "Status tidak terbaca",
        }
    }
}

pub fn halaman() -> AnyView {
    let sesi = expect_context::<Sinyal>();
    let katalog = RwSignal::new(Value::Null);
    let masuk = Memo::new(move |_| sesi.with(|s| s["user"]["must_change"] == false));
    Effect::new(move |_| {
        if masuk.get() {
            spawn_local(async move {
                let v = api::kirim("api/pustaka", None, "").await;
                katalog.try_set(v.unwrap_or_else(|e| json!({"error":e})));
            });
        }
    });
    let keadaan = move |k: &str| sesi.with(|s| katalog.with(|v| Keadaan::dari(s, v, k)));
    let rumpun = RwSignal::new(0_usize);
    view! {
        <div class="pus">
            {pembuka()}
            {gabungan(keadaan)}
            <div class="pus-saring" role="group" aria-label="Rumpun buku">
                {RUMPUN
                    .iter()
                    .enumerate()
                    .map(|(i, n)| {
                        view! {
                            <button
                                aria-pressed=move || (rumpun.get() == i).to_string()
                                on:click=move |_| rumpun.set(i)
                            >
                                {*n}
                            </button>
                        }
                    })
                    .collect_view()}
            </div>
            <div class="pus-rak" aria-live="polite">
                {move || {
                    let pilih = rumpun.get();
                    BUKU.iter()
                        .filter(|b| pilih == 0 || b.rumpun == pilih)
                        .enumerate()
                        .map(|(i, b)| kartu(i, b, keadaan))
                        .collect_view()
                }}
            </div>
            <p class="pus-terbuka">
                "Kalender akademik dan buku SOP di situs ini tetap terbuka untuk umum. "
                <a href=Halaman::Kalender.jalur()>"Buka kalender"</a>
                " · "
                <a href=Halaman::Sop.jalur()>"Cari SOP"</a>
            </p>
            {move || masuk.get().then(lampiran)}
            {move || {
                katalog.with(|v| v["akses"].is_object().then(|| kelola(v)))
            }}
        </div>
    }
    .into_any()
}

/// Panggung pembuka: enam punggung buku di bawah lampu.
fn pembuka() -> impl IntoView {
    view! {
        <section class="pus-buka">
            <div class="pus-cahaya" aria-hidden="true"></div>
            <div class="pus-debu" aria-hidden="true">
                {(0..14).map(|_| view! { <i></i> }).collect_view()}
            </div>
            <div class="pus-kata">
                <p class="pus-arab" lang="ar" dir="rtl">
                    "المكتبة الرقمية"
                </p>
                <h1>"Pustaka Kurikulum"</h1>
                <p>{format!("Enam jilid kurikulum madrasah edisi {EDISI} dalam satu rak.")}</p>
                <p>
                    "Buku kurikulum merupakan dokumen internal madrasah. Pembacaan hanya tersedia bagi akun yang telah memperoleh izin."
                </p>
                <p class="pus-mitra">
                    <img src="/kurikulum/seni/icn.png" alt="" width="34" height="34" />
                    <span>{MITRA}<small>"Mitra digital irsyads.com"</small></span>
                </p>
            </div>
            <div class="pus-panggung">
                {BUKU
                    .iter()
                    .map(|b| {
                        view! {
                            <a
                                class=format!("pus-punggung p{}", b.kunci)
                                href=format!("#buku-{}", b.kunci)
                                aria-label=format!("Buku {}, {}", b.romawi, b.judul)
                            >
                                <b>{b.romawi}</b>
                                <span>{b.judul}</span>
                            </a>
                        }
                    })
                    .collect_view()}
            </div>
        </section>
    }
}
/// Gembok yang terbuka hanya bila pembaca berizin dan tautannya siap.
fn gembok() -> impl IntoView {
    view! {
        <svg class="pus-gembok" viewBox="0 0 24 24" aria-hidden="true">
            <path class="gagang" d="M7.5 11V7.5a4.5 4.5 0 0 1 9 0V11" />
            <path class="badan" d="M5 11h14v10H5z" />
            <path class="lubang" d="M12 14.5v3" />
        </svg>
    }
}
/// Memiringkan buku mengikuti penunjuk. Sentuhan tidak memicu gerakan ini.
fn miring(e: &ev::PointerEvent) {
    if e.pointer_type() != "mouse" {
        return;
    }
    let Some(el) = e
        .current_target()
        .and_then(|t| t.dyn_into::<web_sys::HtmlElement>().ok())
    else {
        return;
    };
    let k = el.get_bounding_client_rect();
    let x = (f64::from(e.client_x()) - k.left()) / k.width().max(1.0) - 0.5;
    let y = (f64::from(e.client_y()) - k.top()) / k.height().max(1.0) - 0.5;
    let gaya = el.style();
    let _ = gaya.set_property("--mx", &format!("{x:.3}"));
    let _ = gaya.set_property("--my", &format!("{y:.3}"));
}
fn kartu(
    urut: usize,
    b: &'static Buku,
    keadaan: impl Fn(&str) -> Keadaan + Copy + Send + Sync + 'static,
) -> impl IntoView {
    let kini = move || keadaan(b.kunci);
    view! {
        <article
            id=format!("buku-{}", b.kunci)
            class=move || {
                let buka = if kini() == Keadaan::Siap { " terbuka" } else { "" };
                format!("pus-kartu p{}{buka}", b.kunci)
            }
            style=format!("--i:{urut}")
        >
            <div class="pus-alas" on:pointermove=move |e| miring(&e)>
                <div class="pus-buku" aria-hidden="true">
                    <div class="lembar"></div>
                    <div class="punggung">
                        <b>{b.romawi}</b>
                        <span>{b.judul}</span>
                    </div>
                    <div class="muka">
                        <img
                            src=format!("/kurikulum/seni/pustaka/{}.svg", b.kunci)
                            alt=""
                            width="320"
                            height="460"
                            loading="lazy"
                            decoding="async"
                        />
                        <div class="tulisan">
                            <img src="/kurikulum/seni/icn.png" alt="" width="40" height="40" />
                            <small>{format!("BUKU {}", b.romawi)}</small>
                            <strong>{b.judul}</strong>
                            <em>{MITRA}<br />"Tahun Pelajaran " {TAHUN}</em>
                        </div>
                    </div>
                </div>
            </div>
            <div class="pus-info">
                <p class="pus-nomor">{format!("Buku {}", b.romawi)}<span>{cap(b.hal)}</span></p>
                <h2>{b.nama}</h2>
                <p>{b.uraian}</p>
                {keterangan(kini)}
                {move || tombol(kini(), b.kunci, &format!("Buku {}", b.romawi))}
            </div>
        </article>
    }
}
/// Edisi dan tebal buku.
fn cap(hal: u16) -> String {
    format!("{EDISI} · {hal} halaman")
}
fn keterangan(kini: impl Fn() -> Keadaan + Copy + Send + Sync + 'static) -> impl IntoView {
    view! {
        <ul class="pus-status">
            <li>{gembok()}{move || kini().label()}</li>
            <li>"Dokumen internal madrasah"</li>
            <li>"Akses terbatas"</li>
            <li>"Telaah internal"</li>
            <li>"Usulan, belum disahkan"</li>
            <li>"Hanya baca"</li>
        </ul>
    }
}
fn tombol(k: Keadaan, kunci: &str, nama: &str) -> AnyView {
    match k {
        Keadaan::Tamu => {
            let kembali = js_sys::encode_uri_component(&Halaman::Pustaka.jalur());
            view! {
                <a
                    class="btn"
                    href=format!("{}?kembali={kembali}", Halaman::Tim.jalur())
                    aria-label=format!("Masuk untuk membaca {nama}")
                >
                    "Masuk untuk membaca"
                </a>
            }
            .into_any()
        }
        Keadaan::TanpaIzin => view! {
            <a
                class="garis"
                href=format!(
                    "{}?baru=akses-buku&buku={}",
                    Halaman::Ajuan.jalur(),
                    js_sys::encode_uri_component(nama),
                )
                aria-label=format!("Ajukan akses {nama}")
            >
                "Ajukan akses"
            </a>
        }
        .into_any(),
        Keadaan::Siap => view! {
            <a
                class="btn"
                target="_blank"
                rel="noopener noreferrer"
                href=format!("/kurikulum/api/pustaka/{kunci}/baca")
                aria-label=format!("Baca {nama} melalui Google Drive, tab baru")
            >
                "Baca Buku"
            </a>
        }
        .into_any(),
        Keadaan::BelumSiap => {
            view! { <p class="pus-tunggu">"Dokumen sedang disiapkan"</p> }.into_any()
        }
        Keadaan::Memeriksa => view! { <p class="pus-tunggu">"Memeriksa akses…"</p> }.into_any(),
        Keadaan::Gagal => {
            view! { <p class="pus-tunggu">"Muat ulang halaman untuk memeriksa akses."</p> }
                .into_any()
        }
    }
}
fn gabungan(keadaan: impl Fn(&str) -> Keadaan + Copy + Send + Sync + 'static) -> impl IntoView {
    let kini = move || keadaan(GABUNGAN);
    view! {
        <section
            class=move || {
                if kini() == Keadaan::Siap { "pus-gabungan terbuka" } else { "pus-gabungan" }
            }
            id="buku-gabungan"
        >
            <div class="pus-kotak" aria-hidden="true">
                {BUKU
                    .iter()
                    .map(|b| view! { <i class=format!("p{}", b.kunci)>{b.romawi}</i> })
                    .collect_view()}
            </div>
            <div class="pus-info">
                <p class="pus-nomor">"Edisi lengkap"<span>{cap(HAL_TERPADU)}</span></p>
                <h2>{TERPADU}</h2>
                <p>"Seluruh jilid dalam satu naskah, untuk staf yang berhak membaca keenam bukunya."</p>
                {keterangan(kini)}
                {move || tombol(kini(), GABUNGAN, TERPADU)}
            </div>
        </section>
    }
}
/// Bahan kerja staf yang bukan buku.
fn lampiran() -> AnyView {
    use crate::halaman::unduh;
    let sop = api::ambil("api/media/sop.json");
    view! {
        <section class="pus-lampiran">
            <h2>"Formulir dan bahan kerja"</h2>
            <p>"Untuk staf yang sudah masuk."</p>
            <div class="filter">
                {unduh("formulir.zip", "Semua formulir")}{unduh("paparan.pdf", "Paparan PDF")}
                {unduh("audit.pdf", "Catatan audit")}
            </div>
            <div class="duo">
                {move || {
                    sop.with(|v| {
                        v["forms"]
                            .as_object()
                            .map(|o| {
                                o.iter()
                                    .map(|(k, r)| unduh(
                                        &format!("{k}.pdf"),
                                        &format!("{k} · {}", teks(&r[1])),
                                    ))
                                    .collect_view()
                            })
                    })
                }}
            </div>
        </section>
    }
    .into_any()
}

/// Rancangan awal untuk ditinjau. Baru berlaku setelah admin menyimpannya.
fn rancangan() -> Value {
    let semua = json!(["kepala", "wakakur"]);
    let tim = json!(["kepala", "koordinator", "wakakur"]);
    let guru = json!(["guru", "kepala", "koordinator", "wakakur"]);
    let mut o = json!({});
    for (k, p) in [
        ("1", &guru),
        ("2", &semua),
        ("3", &guru),
        ("4", &guru),
        ("5", &tim),
        ("6", &semua),
        (GABUNGAN, &semua),
    ] {
        o[k] = json!({"peran":p,"akun":[]});
    }
    o
}
/// Menambah atau mencabut satu nilai pada daftar izin sebuah buku.
fn alih_izin(m: &mut Value, kunci: &str, daftar: &str, nilai: &Value) {
    if m[kunci].is_null() {
        m[kunci] = json!({"peran":[],"akun":[]});
    }
    if let Some(a) = m[kunci][daftar].as_array_mut() {
        if let Some(i) = a.iter().position(|v| v == nilai) {
            a.remove(i);
        } else {
            a.push(nilai.clone());
        }
    }
}
fn kelola(v: &Value) -> AnyView {
    let aksi = Aksi::baru();
    let revisi = v["akses"]["revisi"].clone();
    let matriks = RwSignal::new(v["akses"]["buku"].clone());
    let orang = StoredValue::new(baris(&v["orang"]));
    let tautan = v["tautan"].clone();
    let simpan = move |_| {
        aksi.kirim(
            "pustaka",
            json!({"revisi":revisi,"buku":matriks.get_untracked()}),
            "",
        );
    };
    let semua = BUKU
        .iter()
        .map(|b| (b.kunci, format!("Buku {}. {}", b.romawi, b.nama)))
        .chain([(GABUNGAN, TERPADU.into())]);
    view! {
        <section class="pus-kelola">
            <h2>"Izin membaca"</h2>
            <p>
                "Buku tanpa centang tertutup untuk semua orang. Izin di sini tidak mengubah izin Google Drive, jadi atur keduanya bersama."
            </p>
            <div class="pus-izin">
                {semua
                    .map(|(k, n)| izin(k, &n, tautan[k] == true, matriks, orang))
                    .collect_view()}
            </div>
            {aksi.status()}
            <div class="aksi">
                <button class="btn" disabled=move || aksi.sibuk.get() on:click=simpan>
                    "Simpan izin"
                </button>
                <button class="garis" on:click=move |_| matriks.set(rancangan())>
                    "Isi dengan rancangan awal"
                </button>
            </div>
            <p class="petunjuk">
                "Rancangan awal belum berlaku sebelum disimpan. Buku II, Buku VI, dan Buku Terpadu tidak dapat dibuka untuk seluruh guru; pilih akunnya satu per satu."
            </p>
        </section>
    }
    .into_any()
}
fn izin(
    kunci: &'static str,
    judul: &str,
    siap: bool,
    matriks: Sinyal,
    orang: StoredValue<Vec<Value>>,
) -> impl IntoView {
    let terbatas = matches!(kunci, "2" | "6" | GABUNGAN);
    let punya = move |daftar: &'static str, nilai: Value| {
        move || matriks.with(|m| baris(&m[kunci][daftar]).contains(&nilai))
    };
    let nama = move |id: &Value| {
        orang.with_value(|o| {
            o.iter()
                .find(|x| x["id"] == *id)
                .map_or_else(|| "Akun tidak tersedia".into(), |x| teks(&x["name"]))
        })
    };
    view! {
        <fieldset>
            <legend>{judul.to_owned()}</legend>
            <p class=if siap { "pus-tautan siap" } else { "pus-tautan" }>
                {if siap { "Tautan Drive terpasang" } else { "Tautan Drive belum dipasang" }}
            </p>
            <div class="pus-peran">
                {PERAN
                    .into_iter()
                    .map(|p| {
                        view! {
                            <label>
                                <input
                                    type="checkbox"
                                    disabled=terbatas && p == "guru"
                                    prop:checked=punya("peran", json!(p))
                                    on:change=move |_| {
                                        matriks.update(|m| alih_izin(m, kunci, "peran", &json!(p)));
                                    }
                                />
                                {peran(p)}
                            </label>
                        }
                    })
                    .collect_view()}
            </div>
            <div class="pus-akun">
                {move || {
                    baris(&matriks.get()[kunci]["akun"])
                        .into_iter()
                        .map(|id| {
                            let n = nama(&id);
                            let label = format!("Cabut izin {n}");
                            view! {
                                <button
                                    type="button"
                                    aria-label=label
                                    on:click=move |_| {
                                        matriks.update(|m| alih_izin(m, kunci, "akun", &id));
                                    }
                                >
                                    {n}
                                    {ikon("close")}
                                </button>
                            }
                        })
                        .collect_view()
                }}
                <select
                    aria-label=format!("Tambah akun untuk {judul}")
                    on:change=move |e| {
                        if let Ok(id) = event_target_value(&e).parse::<i64>() {
                            let id = json!(id);
                            if !punya("akun", id.clone())() {
                                matriks.update(|m| alih_izin(m, kunci, "akun", &id));
                            }
                        }
                        event_target::<web_sys::HtmlSelectElement>(&e).set_selected_index(0);
                    }
                >
                    <option value="">"Tambah akun…"</option>
                    {orang
                        .get_value()
                        .into_iter()
                        .filter(|o| o["active"] == true)
                        .map(|o| {
                            let mut n = teks(&o["name"]);
                            let _ = write!(n, " · {}", peran(&teks(&o["role"])));
                            view! { <option value=o["id"].to_string()>{n}</option> }
                        })
                        .collect_view()}
                </select>
            </div>
        </fieldset>
    }
}
