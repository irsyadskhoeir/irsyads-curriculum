//! Ruang kerja staf. Semua isi privat berasal dari API setelah pemeriksaan sesi.
use crate::{
    api::{self, baris, formulir, isi, param, teks, Sinyal},
    tim::{self, Aksi},
    visual::ikon,
    Halaman,
};
use leptos::{ev, prelude::*, task::spawn_local};
use serde_json::{json, Value};
use std::time::Duration;

mod belajar;
mod kelas;
mod rapor;

const JALUR: &str = "api/akademik";
const MENU: [(&str, &str, Halaman); 5] = [
    ("murid", "Data murid", Halaman::Murid),
    ("presensi", "Presensi", Halaman::Presensi),
    ("asesmen", "Asesmen", Halaman::Asesmen),
    ("rapor", "Rapor", Halaman::Rapor),
    ("akses", "Kelola kelas", Halaman::Akademik),
];

#[derive(Clone, Copy)]
struct Ruang {
    simpan: Aksi,
    id: u64,
    versi: u64,
    kelola: bool,
    wali: bool,
    kunci: bool,
}
impl Ruang {
    fn kirim(self, jenis: &str, data: Value) {
        let mut isi = json!({"jenis":jenis});
        if !data.is_null() {
            isi["data"] = data;
        }
        self.simpan.kirim(
            "akademik",
            json!({"aksi":"simpan","kelas":self.id,"versi":self.versi,"isi":isi}),
            "",
        );
    }
    fn tombol(self, label: &'static str) -> impl IntoView {
        view! {<button class="btn" disabled=move||self.simpan.sibuk.get()>{label}</button>}
    }
}
fn nomor(v: &Value) -> u64 {
    v.as_u64().unwrap_or_default()
}
fn angka(f: &web_sys::FormData, k: &str) -> u64 {
    isi(f, k).parse().unwrap_or_default()
}
fn baca(f: &web_sys::FormData, k: &str) -> String {
    isi(f, k).trim().to_owned()
}
fn judul_kelas(k: &Value) -> String {
    let t = nomor(&k["tahun"]);
    format!(
        "{} · {t}/{} · {}",
        teks(&k["nama"]),
        t + 1,
        if k["semester"] == 1 {
            "Ganjil"
        } else {
            "Genap"
        }
    )
}
fn alamat(h: &Halaman, id: u64) -> String {
    format!("{}?kelas={id}", h.jalur())
}
fn pilih(daftar: Vec<String>, nilai: &str) -> impl IntoView {
    daftar
        .into_iter()
        .map(|s| {
            let aktif = s == nilai;
            view! {<option selected=aktif value=s.clone()>{s.clone()}</option>}
        })
        .collect_view()
}
fn kosong(p: &'static str) -> AnyView {
    view! {<p class="ak-kosong">{p}</p>}.into_any()
}

pub fn halaman() -> AnyView {
    tim::gerbang(ruang)
}

async fn muat(token: &str) -> Result<Value, String> {
    let d = api::kirim(JALUR, Some(json!({"aksi":"daftar"})), token).await?;
    let kelola = d["kelola"] == true;
    let kepala = d["kepala"] == true;
    let halaman = Halaman::dari(&window().location().pathname().unwrap_or_default());
    let mut bagian = MENU
        .iter()
        .find(|(_, _, h)| *h == halaman)
        .map_or("murid", |t| t.0);
    if kepala {
        bagian = "rapor";
    } else if bagian == "akses" && !kelola {
        bagian = "murid";
    }
    let daftar = baris(&d["kelas"]);
    let dicari = param("kelas").parse::<u64>().ok();
    let target = daftar.iter().find(|k| {
        dicari.is_none_or(|id| id == nomor(&k["id"])) && (bagian != "rapor" || k["rapor"] == true)
    });
    let mut data = if let Some(k) = target {
        api::kirim(
            JALUR,
            Some(json!({"aksi":"buka","bagian":bagian,"kelas":k["id"]})),
            token,
        )
        .await?
    } else {
        json!({})
    };
    data["daftar"] = json!(daftar);
    data["bagian"] = json!(bagian);
    data["kelola"] = json!(kelola);
    data["kepala"] = json!(kepala);
    Ok(data)
}

fn ruang() -> AnyView {
    let data = RwSignal::new(Value::Null);
    let token = expect_context::<Sinyal>().with_untracked(|s| teks(&s["csrf"]));
    let tutup = RwSignal::new(false);
    let lama = RwSignal::new(false);
    let t = token.clone();
    spawn_local(async move {
        let v = muat(&t).await.unwrap_or_else(|e| json!({"error":e}));
        if tutup.try_get_untracked() == Some(false) {
            data.try_set(v);
        }
    });
    let hapus = move || {
        tutup.try_set(true);
        data.try_set(Value::Null);
    };
    let pergi = window_event_listener(ev::pagehide, move |_| hapus());
    on_cleanup(move || pergi.remove());
    if let Ok(timer) = set_interval_with_handle(
        move || {
            let Some(Some((k, bagian))) = data.try_with_untracked(|v| {
                v["kelas"]
                    .is_object()
                    .then(|| (v["kelas"].clone(), v["bagian"].clone()))
            }) else {
                return;
            };
            let token = token.clone();
            spawn_local(async move {
                let r = api::kirim(
                    JALUR,
                    Some(json!({"aksi":"cek","bagian":bagian,"kelas":k["id"]})),
                    &token,
                )
                .await;
                match r {
                    Ok(v)
                        if v["ajar"] == k["ajar"]
                            && v["wali"] == k["wali"]
                            && v["terkunci"] == k["terkunci"] =>
                    {
                        if v["versi"] != k["versi"] {
                            lama.try_set(true);
                        }
                    }
                    _ => hapus(),
                }
            });
        },
        Duration::from_secs(30),
    ) {
        on_cleanup(move || timer.clear());
    }
    view!{
        <div class="ak">
            {tim::toolbar()}
            {move||if tutup.get(){
                view!{<div class="ak-kotak"><h2>"Tampilan dikunci"</h2><p>"Periksa kembali akses dan versi kelas."</p>
                <button class="btn" on:click=move |_|{let _=window().location().reload();}>"Periksa akses"</button></div>}.into_any()
            }else{data.with(|v|{
                if v.is_null(){return kosong("Memeriksa penugasan kelas…");}
                if v["error"].is_string(){return tim::pesan(&teks(&v["error"]));}
                isi_ruang(v,lama)
            })}}
        </div>
    }.into_any()
}

fn isi_ruang(d: &Value, lama: RwSignal<bool>) -> AnyView {
    let kepala = d["kepala"] == true;
    let k = &d["kelas"];
    let r = Ruang {
        simpan: Aksi::baru(),
        id: nomor(&k["id"]),
        versi: nomor(&k["versi"]),
        kelola: d["kelola"] == true,
        wali: k["wali"] == true,
        kunci: k["terkunci"] == true,
    };
    let b = teks(&d["bagian"]);
    let (_, judul, halaman) = MENU
        .into_iter()
        .find(|t| t.0 == b)
        .unwrap_or_else(|| MENU[0].clone());
    let awal = halaman.jalur();
    let opsi = baris(&d["daftar"])
        .into_iter()
        .filter(|x| b != "rapor" || x["rapor"] == true)
        .collect::<Vec<_>>();
    let ada_rapor = !kepala && baris(&d["daftar"]).iter().any(|x| x["rapor"] == true);
    let isi = if r.id == 0 {
        if r.kelola && b == "akses" {
            kelas::buat(r).into_any()
        } else if r.kelola {
            view!{<div class="ak-kotak"><h2>"Pilih atau buat kelas"</h2><a class="btn" href=Halaman::Akademik.jalur()>"Kelola kelas"</a></div>}.into_any()
        } else if kepala {
            kosong("Belum ada rapor yang diajukan atau disahkan.")
        } else {
            kosong("Tidak ada kelas yang sesuai. Hubungi Admin atau Wakakur untuk memeriksa penugasan.")
        }
    } else {
        match b.as_str() {
            "akses" => kelas::akses(r, d),
            "murid" => kelas::murid(r, d),
            "presensi" => belajar::presensi(r, d),
            "asesmen" => belajar::asesmen(r, d),
            _ => rapor::tampil(r, d),
        }
    };
    view!{
        <section class="ak-hero">
            <div><p>{ikon("lock")}"Ruang akademik · MA ICN"</p><h1>{judul}</h1></div>
            {(!opsi.is_empty()).then(||view!{
                <label>"Kelas dan semester"
                    <select aria-label="Kelas dan semester" on:change=move|e|{
                        if let Ok(id)=event_target_value(&e).parse::<u64>(){api::alih(&format!("{awal}?kelas={id}"));}
                    }>
                        {(r.id==0).then(||view!{<option disabled selected>"Pilih kelas"</option>})}
                        {opsi.iter().map(|x|{let id=nomor(&x["id"]);view!{<option value=id.to_string() selected=id==r.id>{judul_kelas(x)}</option>}}).collect_view()}
                    </select>
                </label>
            })}
        </section>
        <div class="ak-nav" role="navigation" aria-label="Akademik">
            {MENU.into_iter().filter(|(s,_,_)|if kepala{*s=="rapor"}else{match *s{"akses"=>r.kelola,"rapor"=>ada_rapor,_=>true}})
                .map(|(s,n,h)|{
                    let link=if r.id==0||s=="rapor"&&k["rapor"]!=true{h.jalur()}else{alamat(&h,r.id)};
                    view!{<a href=link aria-current=(s==b).then_some("page")>{n}</a>}
                }).collect_view()}
            {(r.id>0).then(||view!{<span class="ak-badge">{teks(&k["tahap"])}</span>})}
        </div>
        <div class="ak-status" aria-live="polite">
            {r.simpan.status()}
            {move||lama.get().then(||view!{<p role="alert">"Data kelas berubah. Muat ulang sebelum menyimpan."</p>})}
        </div>
        {isi}
        <p class="ak-privat">{ikon("lock")}"Data internal madrasah. Keluar dari akun setelah selesai menggunakan perangkat bersama."</p>
    }.into_any()
}
