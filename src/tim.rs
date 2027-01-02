//! Ruang kerja tim. Izin akhir dan pemeriksaan revisi berada di server.
use crate::{
    api::{self, alih, baris, formulir, isi, param, teks, Sinyal},
    data::rentang,
    visual::{ikon, kepala},
};
use leptos::{ev, prelude::*, task::spawn_local};
use serde_json::{json, Value};
use std::time::Duration;
use wasm_bindgen::JsCast;
const TIM: &str = "/kurikulum/tim/";
const PERAN: [(&str, &str); 5] = [
    ("guru", "Guru"),
    ("koordinator", "Koordinator"),
    ("wakakur", "Wakakur"),
    ("kepala", "Kepala Madrasah"),
    ("admin", "Administrator"),
];
const JENIS: [(&str, &str); 4] = [
    ("program", "Program"),
    ("evaluasi", "Evaluasi"),
    ("kebutuhan", "Kebutuhan"),
    ("raker", "Hasil raker"),
];
pub fn peran(k: &str) -> &'static str {
    PERAN.iter().find(|v| v.0 == k).map_or("Tim", |v| v.1)
}
fn nama(k: &str) -> &'static str {
    JENIS
        .iter()
        .find(|v| v.0 == k)
        .map_or("Pantau bersama", |v| v.1)
}
fn taut(k: &str) -> String {
    format!("{TIM}?b={k}")
}
fn lihat(v: &Value) -> String {
    format!("{}&id={}", taut(&teks(&v["kind"])), v["id"])
}
pub fn user() -> Value {
    expect_context::<Sinyal>().get_untracked()["user"].clone()
}
pub fn pesan(k: &str) -> AnyView {
    view! {
        <p class="panel" role="status">
            {k.to_string()}
        </p>
    }
    .into_any()
}
#[derive(Clone, Copy)]
pub struct Aksi {
    pub sibuk: RwSignal<bool>,
    gagal: RwSignal<String>,
    respons: Sinyal,
    sesi: Sinyal,
}
impl Aksi {
    pub fn baru() -> Self {
        Self {
            sibuk: RwSignal::new(false),
            gagal: RwSignal::new(String::new()),
            respons: RwSignal::new(Value::Null),
            sesi: expect_context::<Sinyal>(),
        }
    }
    /// Tujuan kosong memuat ulang halaman. `{id}` diganti nomor hasil simpan.
    pub fn kirim(self, url: &str, payload: Value, tujuan: &str) {
        if self.sibuk.get_untracked() {
            return;
        }
        self.sibuk.set(true);
        self.gagal.set(String::new());
        let token = teks(&self.sesi.get_untracked()["csrf"]);
        let path = format!("api/{url}");
        let to = tujuan.to_owned();
        spawn_local(async move {
            match api::kirim(&path, Some(payload), &token).await {
                Ok(v) if v["temporary"].is_string() => {
                    self.respons.set(v);
                    self.sibuk.set(false);
                }
                Ok(v) if to == "catatan" => alih(&lihat(&v)),
                Ok(_) if to.is_empty() => {
                    let _ = window().location().reload();
                }
                Ok(v) => alih(&to.replace("{id}", &v["id"].to_string())),
                Err(e) => {
                    self.gagal.set(e);
                    self.sibuk.set(false);
                }
            }
        });
    }
    pub fn status(self) -> impl IntoView {
        view! {
            <div aria-live="polite" class="error">
                {move || if self.sibuk.get() { "Menyimpan…".into() } else { self.gagal.get() }}
            </div>
        }
    }
}
#[expect(
    clippy::too_many_lines,
    reason = "Satu templat Leptos dengan setiap elemen dan atribut pada baris terpisah"
)]
fn sandi(ganti: bool, wajib: bool) -> AnyView {
    let a = Aksi::baru();
    let submit = move |e: ev::SubmitEvent| {
        let f = formulir(&e);
        let pw = isi(&f, "password");
        let kembali = param("kembali");
        let lokasi = window().location();
        let tujuan = if kembali.starts_with(TIM.trim_end_matches("tim/"))
            && !kembali.contains(['\\', '\r', '\n'])
        {
            kembali
        } else if lokasi.pathname().unwrap_or_default() == TIM {
            TIM.into()
        } else {
            // Halaman selain ruang tim dibuka lagi setelah sandi diganti.
            format!(
                "{}{}",
                lokasi.pathname().unwrap_or_default(),
                lokasi.search().unwrap_or_default()
            )
        };
        if ganti {
            let baru = isi(&f, "new");
            if baru != isi(&f, "repeat") {
                a.gagal.set("Kata sandi baru belum sama.".into());
                return;
            }
            a.kirim(
                "password",
                json!({"current":pw,"new_password":baru}),
                &tujuan,
            );
        } else {
            a.kirim(
                "login",
                json!({"username":isi(&f,"username"),"password":pw}),
                "",
            );
        }
    };
    view! {
        <section class="masuk">
            <div class="poster">
                <span class="label">"MA ICN · PURWAKARTA"</span>
                <h1>"Ruang tim"</h1>
                <p>"Program, evaluasi, dan tindak lanjut rapat dalam satu ruang kerja."</p>
            </div>
            <div class="isimasuk">
                <span class="label">{ikon("lock")}"Portal internal"</span>
                <h2>{if ganti { "Buat kata sandi baru" } else { "Masuk ke ruang tim" }}</h2>
                <p>
                    {if wajib {
                        "Gunakan sandi sementara sekali lagi, lalu buat sandi baru untuk mengaktifkan akun."
                    } else if ganti {
                        "Perangkat lain akan keluar dari akun ini."
                    } else {
                        "Gunakan akun yang diberikan oleh administrator kurikulum."
                    }}
                </p>
                <form class="isian" method="post" on:submit=submit>
                    {(!ganti)
                        .then(|| {
                            view! {
                                <label>
                                    "Nama pengguna"
                                    <input name="username" required maxlength=40 autocomplete="username" />
                                </label>
                            }
                        })}
                    <label>
                        {if wajib { "Kata sandi sementara" } else { "Kata sandi" }}
                        <input
                            type="password"
                            name="password"
                            maxlength=256
                            required
                            autocomplete="current-password"
                        />
                    </label>
                    {ganti
                        .then(|| {
                            view! {
                                <label>
                                    "Kata sandi baru"
                                    <input
                                        type="password"
                                        name="new"
                                        minlength=12
                                        required
                                        placeholder="Minimal 12 karakter"
                                        autocomplete="new-password"
                                    />
                                </label>
                                <label>
                                    "Ulangi kata sandi baru"
                                    <input
                                        type="password"
                                        name="repeat"
                                        required
                                        autocomplete="new-password"
                                    />
                                </label>
                            }
                        })}
                    {a.status()}
                    <button class="btn" disabled=move || a.sibuk.get()>
                        {if ganti { "Simpan dan masuk" } else { "Masuk" }}
                        {ikon("right")}
                    </button>
                </form>
                {if ganti {
                    view! {
                        <button class="balik" on:click=move |_| a.kirim("logout", json!({}), TIM)>
                            "Keluar dari akun"
                        </button>
                    }
                        .into_any()
                } else {
                    view! { <small>"Lupa kata sandi? Hubungi administrator madrasah."</small> }.into_any()
                }}
            </div>
        </section>
    }.into_any()
}
pub fn ruang() -> AnyView {
    gerbang(|| {
        if param("b") == "sandi" {
            return sandi(true, false);
        }
        dasbor()
    })
}
/// Meminta masuk atau ganti sandi sebelum menampilkan ruang internal.
pub fn gerbang(tampil: fn() -> AnyView) -> AnyView {
    let sesi = expect_context::<Sinyal>();
    view! {
        {move || {
            let s = sesi.get();
            if s.is_null() {
                return pesan("Memeriksa sesi…");
            }
            if s["error"].is_string() {
                return pesan(&teks(&s["error"]));
            }
            if s["user"].is_null() {
                return sandi(false, false);
            }
            if s["user"]["must_change"] == true {
                return sandi(true, true);
            }
            tampil()
        }}
    }
    .into_any()
}
pub fn toolbar() -> impl IntoView {
    let me = user();
    let role = teks(&me["role"]);
    let a = Aksi::baru();
    view! {
        <div class="toolbar">
            <strong>
                {if me["name"] == peran(&role) {
                    format!("@{}", teks(&me["username"]))
                } else {
                    teks(&me["name"])
                }}" · "{peran(&role)}
            </strong>
            <a href=crate::Halaman::Ajuan.jalur()>"Ajuan"</a>
            <a href=crate::Halaman::Jurnal.jalur()>"Jurnal"</a>
            <a href=crate::Halaman::BukuKerja.jalur()>"Buku kerja"</a>
            <a href=crate::Halaman::Ttd.jalur()>"Tanda tangan"</a>
            <a href=TIM>"Pantau bersama"</a>
            {(role == "admin").then(|| view! { <a href=taut("akun")>"Kelola akun"</a> })}
            <a href=taut("sandi")>"Ganti sandi"</a>
            <button on:click=move |_| a.kirim("logout", json!({}), TIM)>"Keluar"</button>
        </div>
        {a.status()}
    }
}
fn dasbor() -> AnyView {
    let admin = user()["role"] == "admin";
    let board = api::ambil("api/board");
    let tab = param("b");
    let utama = tab.is_empty() || tab == "pantau";
    let label = nama(&tab);
    let is_edit = !param("edit").is_empty();
    let offline = sinkron(board, is_edit || tab == "akun");
    let tabcopy = tab;
    let filter = Filter::baru();
    provide_context(filter);
    view! {
        {toolbar()}
        <div class="error">{move || offline.get()}</div>
        {move || {
            let data = board.get();
            if data.is_null() {
                return pesan("Menyiapkan data tim…");
            }
            if data["error"].is_string() {
                return pesan(&teks(&data["error"]));
            }
            if tabcopy == "akun" && admin {
                return akun(&data);
            }
            let id = param("id").parse::<i64>().ok();
            let catatan = baris(&data["entries"]).into_iter().find(|v| v["id"].as_i64() == id);
            if id.is_some() && catatan.is_none() {
                return pesan("Catatan tidak ditemukan.");
            }
            if is_edit {
                if catatan.as_ref().is_some_and(|e| e["editable"] != true)
                    || catatan.is_none() && !baris(&data["create"]).contains(&json!(tabcopy))
                {
                    return pesan("Anda tidak memiliki izin untuk menyunting catatan ini.");
                }
                return editor(&data, &tabcopy, catatan.as_ref());
            }
            if let Some(v) = catatan {
                return detail(&data, &v);
            }
            let records = baris(&data["entries"]);
            let ringkas = JENIS
                .map(|(k, n)| {
                    let list = records.iter().filter(|r| r["kind"] == k).collect::<Vec<_>>();
                    let (kondisi, ringkasan) = match k {
                        "program" => ("Perlu verifikasi", "perlu verifikasi"),
                        "evaluasi" => ("Tuntas", "tuntas"),
                        "kebutuhan" => ("Terpenuhi", "terpenuhi"),
                        _ => ("Disetujui", "disetujui"),
                    };
                    let num = list
                        .iter()
                        .filter(|e| e["data"]["status"] == kondisi || e["stage"] == kondisi)
                        .count();
                    view! {
                        <a href=taut(k) class="panel metrik" class:dipilih=k == tabcopy>
                            <div class="sejajar">{n}{ikon("up")}</div>
                            <h2>{list.len()}</h2>
                            <small>{format!("{num} {ringkasan}")}</small>
                        </a>
                    }
                });
            let boleh = baris(&data["create"]).contains(&json!(tabcopy));
            view! {
                {kepala(
                    "Ruang tim",
                    label,
                    "Perubahan diperiksa setiap 10 detik. Semua draf dapat dibaca oleh tim.",
                )}
                <div class="empat">{ringkas}</div>
                {prioritas(&records, utama, &tabcopy)}
                <div class="aksi">
                    {boleh
                        .then(|| {
                            view! {
                                <a class="btn" href=format!("{}&edit=baru", taut(&tabcopy))>
                                    {format!("+ Tambah {}", nama(&tabcopy).to_lowercase())}
                                </a>
                            }
                        })} <a href="/kurikulum/paparan/" class="garis">
                        {ikon("meet")}
                        "Presentasi raker"
                    </a> <a class="garis" href=taut("pantau")>
                        "Semua catatan"
                    </a>
                </div>
                {daftar(&data, &tabcopy, utama)}
                {utama.then(|| riwayat(&data["events"]))}
            }
                .into_any()
        }}
    }
    .into_any()
}
fn lewat(e: &Value) -> bool {
    let s = teks(&e["data"]["due"]);
    !s.is_empty()
        && aktif(e)
        && s < js_sys::Date::new(&(js_sys::Date::now() + 25_200_000.).into())
            .to_iso_string()
            .as_string()
            .unwrap_or_default()
            .chars()
            .take(10)
            .collect::<String>()
}
fn aktif(e: &Value) -> bool {
    e["percent"].as_i64().map_or_else(
        || {
            !matches!(
                teks(&e["data"]["status"]).as_str(),
                "Tuntas" | "Terpenuhi" | "Dibatalkan" | "Ditolak" | "Terlaksana"
            ) && e["data"]["progress"] != 100
        },
        |x| x < 100,
    )
}
fn pelaksana(data: &Value, e: &Value) -> String {
    baris(&data["users"])
        .iter()
        .find(|u| u["id"] == e["data"]["assignee"])
        .map_or_else(|| teks(&e["data"]["lead"]), |u| teks(&u["name"]))
}
fn tahap(e: &Value) -> impl IntoView {
    let status = teks(&e["stage"]);
    view! {
        <span class="tahap" class:selesai=status == "Disetujui" class:revisi=status == "Perlu revisi">
            {status.clone()}
        </span>
    }
}
fn unduh_csv(list: &[Value]) {
    let mut csv=String::from("\u{feff}Kode;Judul;Tahap;Status;Pelaksana;Tanggal;Tenggat;Kemajuan;Biaya;Uraian;Bukti;Tindak lanjut;Kemajuan lanjutan;Laporan\r\n");
    for e in list {
        let d = &e["data"];
        let row = [
            &e["code"],
            &d["title"],
            &e["stage"],
            &d["status"],
            &e["actor"],
            &d["date"],
            &d["due"],
            &d["progress"],
            &d["amount"],
            &d["body"],
            &d["proof"],
            &d["followup"],
            &e["percent"],
            &e["report"],
        ]
        .map(|v| {
            let mut t = v.as_i64().map_or_else(|| teks(v), |n| n.to_string());
            if t.trim_start().starts_with(['=', '+', '-', '@']) {
                t.insert(0, '\'');
            }
            format!("\"{}\"", t.replace('"', "\"\""))
        });
        csv.push_str(&row.join(";"));
        csv.push_str("\r\n");
    }
    if let Ok(a) = document().create_element("a") {
        let _ = a.set_attribute(
            "href",
            &format!(
                "data:text/csv;charset=utf-8,{}",
                js_sys::encode_uri_component(&csv)
                    .as_string()
                    .unwrap_or_default()
            ),
        );
        let _ = a.set_attribute("download", "kurikulum.csv");
        a.unchecked_into::<web_sys::HtmlAnchorElement>().click();
    }
}
#[expect(
    clippy::too_many_lines,
    reason = "Satu templat Leptos dengan setiap elemen dan atribut pada baris terpisah"
)]
fn daftar(data: &Value, kind: &str, semua: bool) -> impl IntoView {
    let me = user()["id"].clone();
    let Filter { query, st, grup } = expect_context::<Filter>();
    let mut source = baris(&data["entries"]);
    source.retain(|e| semua || e["kind"] == kind);
    for e in &mut source {
        e["actor"] = json!(pelaksana(data, e));
    }
    source.sort_by_key(|e| std::cmp::Reverse((e["updated"].as_i64(), e["revision"].as_i64())));
    let source = StoredValue::new(source);
    let rows = Memo::new(move |_| {
        let (s, t, lingkup) = (query.get().trim().to_lowercase(), st.get(), grup.get());
        source.with_value(|o| {
            o.iter()
                .filter(|e| {
                    if !t.is_empty() && e["stage"] != t {
                        return false;
                    }
                    if !s.is_empty()
                        && ![
                            &e["code"],
                            &e["data"]["title"],
                            &e["data"]["status"],
                            &e["data"]["body"],
                            &e["actor"],
                            &e["data"]["proof"],
                            &e["data"]["followup"],
                        ]
                        .iter()
                        .any(|v| teks(v).to_lowercase().contains(&s))
                    {
                        return false;
                    }
                    match lingkup.as_str() {
                        "saya" => e["data"]["assignee"] == me,
                        "lewat" => lewat(e),
                        "aktif" => e["stage"] == "Disetujui" && aktif(e),
                        "milik" => e["creator"] == me,
                        _ => true,
                    }
                })
                .cloned()
                .collect::<Vec<_>>()
        })
    });
    view! {
        <div class="filter">
            <div class="pencarian">
                {ikon("search")}
                <input
                    type="search"
                    placeholder="Cari judul, status, atau pelaksana…"
                    aria-label="Cari catatan"
                    prop:value=move || query.get()
                    on:input=move |e| query.set(event_target_value(&e))
                />
            </div>
            <select
                aria-label="Tahap"
                prop:value=move || st.get()
                on:change=move |e| st.set(event_target_value(&e))
            >
                <option value="">"Semua tahap"</option>
                {["Draf", "Diajukan", "Perlu revisi", "Disetujui"].map(|t| view! { <option>{t}</option> })}
            </select>
            <select
                aria-label="Lingkup"
                prop:value=move || grup.get()
                on:change=move |e| grup.set(event_target_value(&e))
            >
                <option value="">"Semua data"</option>
                <option value="saya">"Tugas saya"</option>
                <option value="milik">"Dibuat oleh saya"</option>
                <option value="aktif">"Tindak lanjut aktif"</option>
                <option value="lewat">"Lewat tenggat"</option>
            </select>
            <button on:click=move |_| rows.with(|r| unduh_csv(r)) disabled=move || rows.with(Vec::is_empty)>
                {ikon("download")}
                "Unduh CSV"
            </button>
        </div>
        <section class="panel daftar">
            <small role="status">{move || format!("{} catatan", rows.with(Vec::len))}</small>
            {move || {
                rows
                    .get()
                    .into_iter()
                    .map(|e| {
                        let d = &e["data"];
                        let due = teks(&d["due"]);
                        let pct = e["percent"].as_i64().or(d["progress"].as_i64());
                        view! {
                            <a class="datarow" href=lihat(&e)>
                                <div>
                                    <small>{teks(&e["code"])}" · "{teks(&d["status"])}</small>
                                    <strong>{teks(&d["title"])}</strong>
                                    {pct
                                        .map(|n| {
                                            view! {
                                                <small>
                                                    <progress max=100 value=n />
                                                    {format!(" {n}%")}
                                                </small>
                                            }
                                        })}
                                </div>
                                <div>
                                    {teks(&e["actor"])}
                                    <small class:late=lewat(
                                        &e,
                                    )>
                                        {if due.is_empty() {
                                            "Tanpa tenggat".into()
                                        } else {
                                            rentang(&due, &due)
                                        }}
                                    </small>
                                </div>
                                {tahap(&e)}
                                {ikon("up")}
                            </a>
                        }
                    })
                    .collect_view()
            }}
            {move || rows.with(Vec::is_empty).then(|| view! { <p>"Belum ada catatan yang sesuai."</p> })}
        </section>
    }
}

fn field(label: &str, key: &str, ty: &str, v: &Value) -> impl IntoView {
    let val = v.as_i64().map_or_else(|| teks(v), |n| n.to_string());
    let max = match key {
        "progress" | "percent" => Some("100"),
        "amount" => Some("1000000000000"),
        _ => None,
    };
    view! {
        <label>
            {label.to_owned()}
            <input
                type=ty.to_owned()
                name=key.to_owned()
                value=val
                min=(ty == "number").then_some("0")
                max=max
                required=matches!(key, "title" | "name" | "username" | "percent")
            />
        </label>
    }
}
fn area(label: &str, key: &str, v: &Value) -> impl IntoView {
    view! {
        <label>
            {label.to_owned()}
            <textarea
                name=key.to_owned()
                rows=3
                maxlength=match key {
                    "body" => 4500,
                    "followup" => 2500,
                    _ => 1500,
                }
                prop:value=teks(v)
            />
        </label>
    }
}
#[expect(
    clippy::too_many_lines,
    reason = "Satu templat Leptos dengan setiap elemen dan atribut pada baris terpisah"
)]
fn editor(data: &Value, tab: &str, old: Option<&Value>) -> AnyView {
    let aksi = Aksi::baru();
    let e = old.cloned().unwrap_or(Value::Null);
    let kind = old.map_or_else(|| tab.to_owned(), |v| teks(&v["kind"]));
    let d = &e["data"];
    let label = nama(&kind);
    let rapat = kind == "raker";
    let need = kind == "kebutuhan";
    let eval = kind == "evaluasi";
    let mut statuses = baris(&data["statuses"][&kind]);
    if !d["status"].is_null() && !statuses.contains(&d["status"]) {
        statuses.push(d["status"].clone());
    }
    let manage = matches!(teks(&user()["role"]).as_str(), "wakakur" | "admin");
    let parent = d["program_id"]
        .as_i64()
        .or_else(|| param("program").parse().ok());
    let back = old.map_or_else(|| taut(&kind), lihat);
    let snapshot = StoredValue::new(e.clone());
    let kind_save = StoredValue::new(kind.clone());
    let checks = baris(&e["source"][4]);
    let count = checks.len();
    let on_save = move |event: ev::SubmitEvent| {
        let f = formulir(&event);
        let n = |k: &str| isi(&f, k).parse::<i64>().ok();
        let old = snapshot.get_value();
        let mut out = json!({"checks":(0..count).map(|i|f.has(&format!("c{i}"))).collect::<Vec<_>>(),"assignee":old["data"]["assignee"]});
        for k in [
            "title", "body", "lead", "date", "due", "proof", "followup", "status",
        ] {
            out[k] = json!(isi(&f, k));
        }
        for k in ["program_id", "progress", "amount"] {
            out[k] = json!(n(k));
        }
        if manage {
            out["assignee"] = json!(n("assignee"));
        }
        if old.is_null() {
            aksi.kirim(
                "entries",
                json!({"kind":kind_save.get_value(),"data":out}),
                "catatan",
            );
        } else {
            aksi.kirim(
                &format!("entries/{}", old["id"]),
                json!({"action":"save","revision":old["revision"],"data":out}),
                "catatan",
            );
        }
    };
    view! {
        <a class="balik" href=back.clone()>
            {ikon("left")}
            {label}
        </a>
        {kepala(
            "Draf tim",
            &format!("{} {}", if old.is_none() { "Tambah" } else { "Sunting" }, label.to_lowercase()),
            "Gunakan informasi kegiatan. Jangan mencatat identitas atau nilai perorangan murid.",
        )}
        <form class="panel isian editor" method="post" on:submit=on_save>
            {field("Judul", "title", "text", &d["title"])}
            {(kind != "program")
                .then(|| {
                    view! {
                        <label>
                            "Program terkait"<select name="program_id" required=eval>
                                <option value="">"Pilih program"</option>
                                {baris(&data["entries"])
                                    .into_iter()
                                    .filter(|p| p["kind"] == "program")
                                    .map(|p| {
                                        view! {
                                            <option
                                                value=p["id"].to_string()
                                                selected=p["id"].as_i64() == parent
                                            >
                                                {teks(&p["code"])}
                                                " · "
                                                {teks(&p["data"]["title"])}
                                            </option>
                                        }
                                    })
                                    .collect_view()}
                            </select>
                        </label>
                    }
                })}
            <div class="duo">
                <label>
                    "Status kegiatan"
                    <select name="status">
                        {statuses
                            .into_iter()
                            .map(|s| view! { <option selected=s == d["status"]>{teks(&s)}</option> })
                            .collect_view()}
                    </select>
                </label>
                {field("Kemajuan (%)", "progress", "number", &d["progress"])}
            </div>
            {area(
                if rapat {
                    "Rumusan hasil rapat"
                } else if eval {
                    "Temuan dan hasil evaluasi"
                } else if need {
                    "Rincian kebutuhan"
                } else {
                    "Tujuan dan pelaksanaan"
                },
                "body",
                &d["body"],
            )}
            {need.then(|| field("Usulan biaya (Rp)", "amount", "number", &d["amount"]))}
            {checks
                .into_iter()
                .enumerate()
                .map(|(i, t)| {
                    view! {
                        <label class="cek">
                            <input type="checkbox" name=format!("c{i}") checked=d["checks"][i] == true />
                            {teks(&t)}
                        </label>
                    }
                })
                .collect_view()}
            <div class="duo">
                {field(if rapat { "Tanggal rapat" } else { "Tanggal kegiatan" }, "date", "date", &d["date"])}
                {field("Tenggat tindak lanjut", "due", "date", &d["due"])}
            </div>
            {field("Penanggung jawab", "lead", "text", &d["lead"])}
            {manage
                .then(|| {
                    view! {
                        <label>
                            "Akun pelaksana"<select name="assignee">
                                <option value="">"Belum ditugaskan"</option>
                                {baris(&data["users"])
                                    .into_iter()
                                    .filter(|u| {
                                        u["id"] == d["assignee"]
                                            || u["active"] == true && u["role"] != "kepala"
                                                && !(u["role"] == "guru" && kind == "program")
                                    })
                                    .map(|u| {
                                        view! {
                                            <option
                                                value=u["id"].to_string()
                                                selected=u["id"] == d["assignee"]
                                            >
                                                {teks(&u["name"])}
                                                " · "
                                                {peran(&teks(&u["role"]))}
                                            </option>
                                        }
                                    })
                                    .collect_view()}
                            </select>
                        </label>
                    }
                })}
            {area("Tindak lanjut", "followup", &d["followup"])}
            {area("Bukti atau tautan dokumen", "proof", &d["proof"])}
            {aksi.status()}
            <div class="aksi">
                <button class="btn" disabled=move || aksi.sibuk.get()>
                    "Simpan draf"
                </button>
                <a class="garis" href=back>
                    "Batal"
                </a>
            </div>
        </form>
    }.into_any()
}
fn riwayat(events: &Value) -> impl IntoView {
    view! {
        <section class="panel riwayat">
            <h3>"Riwayat aktivitas"</h3>
            {baris(events)
                .into_iter()
                .map(|r| {
                    let waktu = js_sys::Date::new(
                            &((r["stamp"].as_f64().unwrap_or_default() + 25_200.) * 1000.).into(),
                        )
                        .to_iso_string()
                        .as_string()
                        .unwrap_or_default();
                    let when = waktu.get(..16).unwrap_or_default().replace('T', " ");
                    view! {
                        <div>
                            <small>{when}" WIB · "{teks(&r["name"])}</small>
                            <strong>{teks(&r["action"])}" "{teks(&r["code"])}</strong>
                            <p>{teks(&r["note"])}</p>
                            {r["entry"]
                                .is_number()
                                .then(|| view! { <a href=lihat_event(&r)>{teks(&r["title"])}</a> })}
                            {(!r["previous"].is_null())
                                .then(|| {
                                    view! {
                                        <details>
                                            <summary>"Versi sebelumnya"</summary>
                                            {keterangan(&r["previous"])}
                                        </details>
                                    }
                                })}
                        </div>
                    }
                })
                .collect_view()}
        </section>
    }
}
fn lihat_event(e: &Value) -> String {
    format!("{}&id={}", taut(&teks(&e["kind"])), e["entry"])
}
fn keterangan(e: &Value) -> impl IntoView {
    let d = &e["data"];
    view! {
        <h3>{teks(&d["title"])}</h3>
        <p class="salin">{teks(&d["body"])}</p>
        <dl>
            {[
                ("Tahap", &e["stage"]),
                ("Status", &d["status"]),
                ("Pelaksana", &d["lead"]),
                ("Tanggal", &d["date"]),
                ("Tenggat", &d["due"]),
                ("Kemajuan (%)", &d["progress"]),
                ("Usulan biaya (Rp)", &d["amount"]),
                ("Tindak lanjut", &d["followup"]),
                ("Bukti", &d["proof"]),
                ("Pelaksanaan (%)", &e["percent"]),
                ("Laporan", &e["report"]),
            ]
                .into_iter()
                .filter(|(_, v)| !v.is_null() && v.as_str() != Some(""))
                .map(|(k, v)| {
                    let val = v.as_i64().map_or_else(|| teks(v), |n| n.to_string());
                    view! {
                        <dt>{k}</dt>
                        <dd class="salin">
                            {if k == "Bukti" && val.starts_with("https://") {
                                view! {
                                    <a class="balik" href=val target="_blank" rel="noreferrer">
                                        "Buka bukti"
                                        {ikon("up")}
                                    </a>
                                }
                                    .into_any()
                            } else {
                                val.into_any()
                            }}
                        </dd>
                    }
                })
                .collect_view()}
        </dl>
    }
}
#[expect(
    clippy::too_many_lines,
    reason = "Satu templat Leptos dengan setiap elemen dan atribut pada baris terpisah"
)]
fn detail(data: &Value, e: &Value) -> AnyView {
    let dirty = expect_context::<RwSignal<bool>>();
    let id = e["id"].to_string();
    let rev = e["revision"].as_i64().unwrap_or_default();
    let asal = &e["source"];
    let d = &e["data"];
    let jenis = teks(&e["kind"]);
    let link = lihat(e);
    let edit = e["editable"] == true;
    let review = e["reviewable"] == true;
    let reopen = e["stage"] == "Disetujui" && user()["role"] == "kepala";
    let path = StoredValue::new(format!("entries/{id}"));
    let hist = api::ambil(&format!("api/entries/{id}/history"));
    let aksi = Aksi::baru();
    let note = RwSignal::new(String::new());
    let act = move |op: &'static str, n: &'static str| {
        view! {
            <button
                class=if op == "comment" { "garis" } else { "btn" }
                disabled=move || aksi.sibuk.get()
                on:click=move |_| {
                    aksi
                        .kirim(
                            &path.get_value(),
                            json!({"action":op,"revision":rev,"note":note.get_untracked()}),
                            "",
                        );
                }
            >
                {n}
            </button>
        }
    };
    let refs = baris(&data["entries"])
        .into_iter()
        .filter(|r| r["id"] == d["program_id"] || r["data"]["program_id"] == e["id"])
        .collect::<Vec<_>>();
    view! {
        <a class="balik" href=taut(&jenis)>
            {ikon("left")}
            {nama(&jenis)}
        </a>
        {kepala(
            &format!("{} · Versi {rev}", teks(&e["code"])),
            &teks(&d["title"]),
            &format!("Akun pelaksana · {}", pelaksana(data, e)),
        )}
        <div class="aksi">
            {tahap(e)}
            {edit
                .then(|| {
                    view! {
                        <a class="btn" href=format!("{link}&edit=ya")>
                            "Sunting"
                        </a>
                    }
                })}
            {(jenis == "program" && baris(&data["create"]).contains(&json!("evaluasi")))
                .then(|| {
                    view! {
                        <a class="garis" href=format!("{}&edit=baru&program={id}", taut("evaluasi"))>
                            "Tambah evaluasi"
                        </a>
                    }
                })}
            {refs
                .iter()
                .map(|r| {
                    view! {
                        <a class="garis" href=lihat(r)>
                            {teks(&r["code"])}
                            " · "
                            {teks(&r["data"]["title"])}
                        </a>
                    }
                })
                .collect_view()}
        </div>
        <div class="detail" on:input=move |_| dirty.set(true)>
            <div>
                {asal
                    .is_object()
                    .then(|| {
                        view! {
                            <section class="panel call">
                                <h3>"Usulan awal"</h3>
                                <p>{teks(&asal["ask"])}{teks(&asal["action"])}</p>
                                <small>
                                    {teks(&asal["lead"])}" · "{teks(&asal["due"])}{teks(&asal["when"])}" · "
                                    {teks(&asal["proof"])}
                                </small>
                            </section>
                        }
                    })}
                <section class="panel">
                    {keterangan(e)}
                    {baris(&asal[4])
                        .into_iter()
                        .enumerate()
                        .map(|(i, c)| {
                            view! { <p>{if d["checks"][i] == true { "✓ " } else { "○ " }}{teks(&c)}</p> }
                        })
                        .collect_view()}
                    {baris(&asal[5])
                        .iter()
                        .map(|f| crate::halaman::unduh(&format!("{}.pdf", teks(f)), &teks(f)))
                        .collect_view()}
                    {asal[6]
                        .as_i64()
                        .map(|n| {
                            view! {
                                <a class="garis" href=if n==47 {"/kurikulum/sop/r36a-47/".to_owned()}else{format!("/kurikulum/sop/sop-kur-{n:02}/")}>
                                    "Lihat SOP"
                                </a>
                            }
                        })}
                </section>
                {if e["can_report"] == true {
                    view! {
                        <form
                            class="panel isian"
                            method="post"
                            on:submit=move |ev: ev::SubmitEvent| {
                                let f = formulir(&ev);
                                aksi.kirim(
                                    &path.get_value(),
                                    json!(
                                        {"action":"report","revision":rev,"percent":isi(&f,"percent").parse::<u8>().ok(),"note":isi(&f,"note")}
                                    ),
                                    "",
                                );
                            }
                        >
                            <h3>"Pelaksanaan tindak lanjut"</h3>
                            {field("Kemajuan (%)", "percent", "number", &Value::Null)}
                            {area("Hasil atau bukti pelaksanaan", "note", &Value::Null)}
                            <button class="btn">"Simpan laporan"</button>
                            {aksi.status()}
                        </form>
                    }
                        .into_any()
                } else {
                    ().into_any()
                }} <div class="panel">
                    <h3>{if review { "Tinjauan Kepala Madrasah" } else { "Catatan bersama" }}</h3>
                    <p>
                        {if edit {
                            "Lengkapi uraian, bukti dan pelaksana sebelum mengajukan."
                        } else if review || reopen {
                            "Tuliskan dasar keputusan atau bagian yang perlu diperbaiki."
                        } else {
                            "Komentar dapat dibaca oleh tim."
                        }}
                    </p>
                    <textarea
                        aria-label="Catatan tim"
                        rows=3
                        maxlength=1500
                        placeholder="Tulis catatan…"
                        on:input=move |ev| note.set(event_target_value(&ev))
                    />
                    {aksi.status()}
                    <div class="aksi">
                        {edit.then(|| act("submit", "Ajukan"))}{review.then(|| act("approve", "Setujui"))}
                        {review.then(|| act("return", "Minta revisi"))}
                        {reopen.then(|| act("reopen", "Buka kembali"))}{act("comment", "Komentari")}
                    </div>
                </div>
            </div>
            <aside>
                {move || {
                    let ev = hist.get();
                    if ev.is_array() {
                        riwayat(&ev).into_any()
                    } else {
                        pesan(ev["error"].as_str().unwrap_or("Memuat riwayat…"))
                    }
                }}
            </aside>
        </div>
    }.into_any()
}

#[expect(
    clippy::too_many_lines,
    reason = "Satu templat Leptos dengan setiap elemen dan atribut pada baris terpisah"
)]
fn akun(data: &Value) -> AnyView {
    let a = Aksi::baru();
    let users = baris(&data["users"]);
    let me = user()["id"].clone();
    let id = param("akun").parse::<i64>().ok();
    let u = users
        .iter()
        .find(|u| u["id"].as_i64() == id && u["id"] != me)
        .cloned()
        .unwrap_or(Value::Null);
    let add = u.is_null();
    let target = StoredValue::new(u.clone());
    let change = move |op: &'static str, name: &'static str| {
        view! {
            <button
                type="button"
                class="garis"
                on:click=move |_| {
                    if window()
                        .confirm_with_message(&format!("{name} dan akhiri sesi pengguna ini?"))
                        .unwrap_or_default()
                    {
                        let u = target.get_value();
                        a.kirim(
                            &format!("users/{}", u["id"]),
                            json!({"action":op,"revision":u["revision"]}),
                            &taut("akun"),
                        );
                    }
                }
            >
                {name}
            </button>
        }
    };
    let submit = move |e: ev::SubmitEvent| {
        let f = formulir(&e);
        let u = target.get_value();
        let payload = json!({"name":isi(&f,"name"),"role":isi(&f,"role")});
        if add {
            let mut b = payload;
            b["username"] = json!(isi(&f, "username"));
            a.kirim("users", b, &taut("akun"));
        } else {
            let mut b = payload;
            b["action"] = json!("edit");
            b["revision"] = u["revision"].clone();
            a.kirim(&format!("users/{}", u["id"]), b, &taut("akun"));
        }
    };
    view! {
        {kepala(
            "Administrator",
            "Kelola akun",
            "Berikan akun hanya kepada staf berwenang. Semua akun aktif dapat membaca draf, dokumen internal dan riwayat tim.",
        )}
        <div class="detail">
            <section class="panel">
                {users
                    .into_iter()
                    .map(|r| {
                        view! {
                            <div class="sejajar pengguna">
                                <div>
                                    <b>{teks(&r["name"])}</b>
                                    <small>
                                        "@"{teks(&r["username"])}" · "{peran(&teks(&r["role"]))}" · "
                                        {if r["active"] != true {
                                            "Nonaktif"
                                        } else if r["must_change"] == true {
                                            "Sandi sementara"
                                        } else {
                                            "Aktif"
                                        }}
                                    </small>
                                </div>
                                {(r["id"] != me)
                                    .then(|| {
                                        view! {
                                            <a
                                                href=format!("{}&akun={}", taut("akun"), r["id"])
                                                class="garis"
                                            >
                                                "Kelola"
                                            </a>
                                        }
                                    })}
                            </div>
                        }
                    })
                    .collect_view()}
            </section>
            <aside>
                <form
                    class="panel isian"
                    method="post"
                    hidden=move || a.respons.with(|v| !v.is_null())
                    on:submit=submit
                >
                    <h3>{if add { "Tambah akun" } else { "Sunting akun" }}</h3>
                    {if add {
                        field("Nama pengguna", "username", "text", &Value::Null).into_any()
                    } else {
                        view! { <p>{teks(&u["username"])}</p> }.into_any()
                    }}
                    {field("Nama lengkap", "name", "text", &u["name"])}
                    <label>
                        "Peran"
                        <select name="role">
                            {PERAN
                                .map(|(k, n)| {
                                    view! {
                                        <option value=k selected=u["role"] == k>
                                            {n}
                                        </option>
                                    }
                                })}
                        </select>
                    </label>
                    {a.status()}
                    <button class="btn" disabled=move || a.sibuk.get()>
                        {if add { "Buat akun" } else { "Simpan akun" }}
                    </button>
                    {(!add)
                        .then(|| {
                            view! {
                                {if u["active"] == true {
                                    view! {
                                        {change("reset", "Atur ulang sandi")}
                                        {change("disable", "Nonaktifkan")}
                                    }
                                        .into_any()
                                } else {
                                    change("enable", "Aktifkan").into_any()
                                }}
                                <a class="balik" href=taut("akun")>
                                    "Batal"
                                </a>
                            }
                        })}
                </form>
                {move || {
                    let v = a.respons.get();
                    v["temporary"]
                        .is_string()
                        .then(|| {
                            view! {
                                <div class="panel call">
                                    <h3>"Akses sementara · "{teks(&v["username"])}</h3>
                                    <p>
                                        "Kirim secara pribadi. Sandi hanya ditampilkan sekali dan berlaku tujuh hari."
                                    </p>
                                    <output>{teks(&v["temporary"])}</output>
                                    <a class="btn" href=taut("akun")>
                                        "Tutup"
                                    </a>
                                </div>
                            }
                        })
                }}
            </aside>
        </div>
    }.into_any()
}
fn sinkron(board: Sinyal, pause: bool) -> RwSignal<String> {
    let dirty = RwSignal::new(false);
    provide_context(dirty);
    let offline = RwSignal::new(String::new());
    if !pause {
        let interval = set_interval_with_handle(
            move || {
                if document().hidden() {
                    return;
                }
                let before = board.get_untracked();
                let url = format!(
                    "api/board?since={}",
                    before["revision"].as_i64().unwrap_or_default()
                );
                spawn_local(async move {
                    match api::kirim(&url, None, "").await {
                        Ok(v) if v["user"] != before["user"] && before["user"].is_number() => {
                            let _ = window().location().reload();
                        }
                        Ok(v) => {
                            if dirty.get_untracked() && v["unchanged"] != true {
                                offline.try_set("Ada perubahan baru. Salin catatan Anda sebelum memuat ulang halaman.".to_owned());
                                return;
                            }
                            offline.try_set(String::new());
                            if v["unchanged"] != true
                                && v["revision"].as_i64()
                                    >= board.get_untracked()["revision"].as_i64()
                            {
                                board.try_set(v);
                            }
                        }
                        Err(e) => {
                            offline.try_set(e);
                        }
                    }
                });
            },
            Duration::from_secs(10),
        );
        if let Ok(i) = interval {
            on_cleanup(move || i.clear());
        }
    }
    offline
}

#[derive(Clone, Copy)]
struct Filter {
    query: RwSignal<String>,
    st: RwSignal<String>,
    grup: RwSignal<String>,
}
impl Filter {
    fn baru() -> Self {
        Self {
            query: RwSignal::new(String::new()),
            st: RwSignal::new(String::new()),
            grup: RwSignal::new(String::new()),
        }
    }
}
fn prioritas(entries: &[Value], semua: bool, kind: &str) -> impl IntoView {
    let filter = expect_context::<Filter>();
    let me = user()["id"].clone();
    let rows = entries
        .iter()
        .filter(|e| semua || e["kind"] == kind)
        .collect::<Vec<_>>();
    let tugas = rows.iter().filter(|e| e["data"]["assignee"] == me).count();
    let menunggu = rows.iter().filter(|e| e["stage"] == "Diajukan").count();
    let terlambat = rows.iter().filter(|e| lewat(e)).count();
    let lanjut = rows
        .iter()
        .filter(|e| e["stage"] == "Disetujui" && aktif(e))
        .count();
    let cepat =
        move |label: &'static str, angka: usize, grup: &'static str, tahap: &'static str| {
            view! {
                <button on:click=move |_| {
                    filter.query.set(String::new());
                    filter.st.set(tahap.to_owned());
                    filter.grup.set(grup.to_owned());
                }>
                    <b>{angka}</b>
                    {label}
                </button>
            }
        };
    view! {
        <div class="prioritas">
            {cepat("Tugas saya", tugas, "saya", "")}{cepat("Menunggu persetujuan", menunggu, "", "Diajukan")}
            {cepat("Tindak lanjut", lanjut, "aktif", "")}{cepat("Lewat tenggat", terlambat, "lewat", "")}
        </div>
    }
}
