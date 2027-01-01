//! Pustaka digital. Halaman ini hanya katalog: isi buku dibuka lewat Google Drive
//! setelah server memeriksa sesi dan izin.
use crate::{
    api::{self, baris, teks, Sinyal},
    tim::{peran, Aksi},
    visual::ikon,
    Halaman,
};
use leptos::{prelude::*, task::spawn_local};
use serde_json::{json, Value};
use std::fmt::Write;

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
    let identitas = Memo::new(move |_| {
        sesi.with(|s| {
            let u = &s["user"];
            (u["must_change"] == false && u["active"] == true)
                .then(|| (u["id"].as_i64(), u["revision"].as_i64(), teks(&u["role"])))
        })
    });
    Effect::new(move |_| {
        katalog.set(Value::Null);
        if let Some(akun) = identitas.get() {
            spawn_local(async move {
                let v = api::kirim("api/pustaka", None, "").await;
                if identitas.try_get_untracked() == Some(Some(akun)) {
                    katalog.try_set(v.unwrap_or_else(|e| json!({"error":e})));
                }
            });
        }
    });
    let keadaan = move |k: &str| sesi.with(|s| katalog.with(|v| Keadaan::dari(s, v, k)));
    let rumpun = RwSignal::new(0_usize);
    let kueri = RwSignal::new(String::new());
    let hasil = Memo::new(move |_| {
        let q = kueri.get().trim().to_lowercase();
        let jenis = rumpun.get();
        BUKU.iter()
            .enumerate()
            .filter_map(|(i, b)| ((jenis == 0 || jenis == b.rumpun) && sesuai(b, &q)).then_some(i))
            .collect::<Vec<_>>()
    });
    let jeda = RwSignal::new(false);
    view! {
        <div class="pus" class:pus-jeda=move || jeda.get()>
            {pembuka(keadaan,jeda)}
            <div class="pus-cari" id="koleksi">
                <h2>"Koleksi per jilid"</h2>
                <label>{ikon("search")}<input type="search" aria-label="Cari buku" placeholder="Cari judul atau topik…" maxlength="80"
                    prop:value=move || kueri.get() on:input=move |e| kueri.set(event_target_value(&e)) /></label>
            </div>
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
            <div role="status" class="pus-hasil">
                {move || match hasil.get().len() {
                    0 => "Tidak ada buku yang cocok.".to_owned(),
                    6 => String::new(),
                    n => format!("{n} dari 6 jilid"),
                }}
                {move || (hasil.get().len()<6).then(|| view!{
                    <button on:click=move |_| {rumpun.set(0);kueri.set(String::new());}>"Tampilkan semua"</button>
                })}
            </div>
            <div class="pus-rak">
                {move || hasil.get().into_iter().enumerate().map(|(i,n)| kartu(i,&BUKU[n],keadaan)).collect_view()}
            </div>
            <p class="pus-terbuka">
                "Layanan publik "
                <a href=Halaman::Kalender.jalur()>"Buka kalender"</a>
                " · "
                <a href=Halaman::Sop.jalur()>"Cari SOP"</a>
            </p>
            {move || identitas.get().is_some().then(lampiran)}
            {move || {
                katalog.with(|v| (identitas.get().is_some_and(|u| u.2 == "admin") && v["akses"].is_object()).then(|| kelola(v)))
            }}
        </div>
    }
    .into_any()
}

fn sesuai(b: &Buku, q: &str) -> bool {
    let istilah = match b.kunci {
        "3" => "sop",
        "6" => "sumber daya manusia",
        "2" => "biaya",
        _ => "",
    };
    let cari = format!("{} {} {} {}", b.kunci, b.nama, b.uraian, istilah).to_lowercase();
    q.split_whitespace()
        .filter(|k| !matches!(*k, "buku" | "jilid"))
        .all(|k| {
            if ["i", "ii", "iii", "iv", "v", "vi"].contains(&k) {
                b.romawi.eq_ignore_ascii_case(k)
            } else {
                cari.contains(k)
            }
        })
}

fn pembuka(
    keadaan: impl Fn(&str) -> Keadaan + Copy + Send + Sync + 'static,
    jeda: RwSignal<bool>,
) -> impl IntoView {
    let kini = move || keadaan(GABUNGAN);
    view! {
        <section class="pus-buka" id="buku-gabungan" class:terbuka=move || kini()==Keadaan::Siap>
            <div class="pus-kata">
                <p class="pus-edisi">{format!("MA ICN   /   {TAHUN}   /   {EDISI}")}</p>
                <h1>"Pustaka "<em>"Kurikulum"</em></h1>
                <p class="pus-judul">{TERPADU} <span>{format!(" · {HAL_TERPADU} halaman")}</span></p>
                <p class="pus-ringkas">"Usulan untuk telaah internal, belum disahkan. Hanya dapat dibaca di Google Drive oleh akun yang diizinkan."</p>
                {keterangan(kini)}
                <div class="pus-aksi">
                    {move || tombol(kini(), GABUNGAN, TERPADU)}
                    <a href="#koleksi">"Lihat enam jilid"{ikon("down")}</a>
                </div>
            </div>
            <div class="pus-panggung" aria-hidden="true">
                <div class="pus-lengkung">
                    <div class="pus-cahaya"></div>
                    <div class="pus-debu">{(0..12).map(|_|view!{<i></i>}).collect_view()}</div>
                    <p lang="ar" dir="rtl">"المكتبة الرقمية"</p>
                    <div class="pus-deret">
                        {BUKU.iter().enumerate().map(|(i,b)| view!{
                            <div class=format!("pus-punggung p{}",b.kunci) style=format!("--j:{i}")>
                                <b>{b.romawi}</b><span>{b.judul}</span><i></i>
                            </div>
                        }).collect_view()}
                    </div>
                </div>
            </div>
            <button class="pus-putar" type="button" aria-pressed=move || jeda.get().to_string()
                aria-label="Jeda animasi" title=move || if jeda.get() {"Lanjutkan animasi"} else {"Jeda animasi"}
                on:click=move |_| jeda.update(|x| *x = !*x)>
                <svg viewBox="0 0 24 24" aria-hidden="true"><path d=move || if jeda.get() {"M6 4L20 12L6 20Z"} else {"M5 4H10V20H5ZM14 4H19V20H14Z"}/></svg>
            </button>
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
            <div class="pus-alas">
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
/// Bahan kerja staf yang bukan buku.
fn lampiran() -> AnyView {
    use crate::halaman::unduh;
    let sop = RwSignal::new(None::<Sinyal>);
    view! {
        <section class="pus-lampiran">
            <h2>"Formulir dan bahan kerja"</h2>
            <p>"Untuk staf yang sudah masuk."</p>
            <div class="filter">
                {unduh("formulir.zip", "Semua formulir")}{unduh("paparan.pdf", "Paparan PDF")}
                {unduh("audit.pdf", "Catatan audit")}
            </div>
            <button class="garis" hidden=move || sop.get().is_some()
             on:click=move |_| sop.set(Some(api::ambil("api/media/sop.json")))> "Pilih formulir satu per satu" </button>
            <div class="duo" role="status">
                {move || {
                    sop.get().map(|data| data.with(|v| {
                        if v.is_null(){return view!{<p>"Memuat formulir…"</p>}.into_any();}
                        if v.get("error").is_some(){return view!{<p>"Daftar formulir belum tersedia."</p>}.into_any();}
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
                    .into_any()}))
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
    let awal = revisi == 0;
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
                <button class="garis" hidden=!awal on:click=move |_| matriks.set(rancangan())>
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cari_buku_dan_status() {
        assert!(sesuai(&BUKU[2], "sop"));
        assert!(sesuai(&BUKU[1], "buku ii anggaran"));
        assert!(!sesuai(&BUKU[2], "jilid ii"));
        assert!(sesuai(&BUKU[5], "beban guru"));
        let user = json!({"user":{"must_change":false}});
        assert!(
            Keadaan::dari(
                &user,
                &json!({"buku":{"2":{"boleh":false,"siap":true}}}),
                "2"
            ) == Keadaan::TanpaIzin
        );
        assert!(Keadaan::dari(&Value::Null, &Value::Null, "1") == Keadaan::Memeriksa);
    }
}
