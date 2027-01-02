use super::{nama, HASIL};
use crate::{
    api::{baris, formulir, isi, param, teks},
    tim::{pesan, Aksi},
    visual::ikon,
};
use leptos::{ev, prelude::*};
use serde_json::{json, Value};

// Daftar bantu sesuai bagian Peralatan/Perlengkapan SOP-KUR-02. Kedua buku dikirim bersama.
const KOMPONEN: [&str; 12] = [
    "Capaian Pembelajaran",
    "Alur Tujuan Pembelajaran",
    "Modul ajar",
    "Penetapan KKTP",
    "Kode etik",
    "Ikrar guru",
    "Tata tertib",
    "Pembiasaan guru",
    "Kalender pendidikan",
    "Alokasi waktu",
    "Program tahunan",
    "Program semester",
];

fn ceklis(awal: &str) -> AnyView {
    let nilai = KOMPONEN.map(|s| RwSignal::new(awal.lines().any(|x| x == s)));
    let kelompok = |mulai: usize, akhir: usize| {
        (mulai..akhir).map(|i|{
            let pilih=nilai[i];
            view!{<label class="gr-centang">
                <input type="checkbox" name=format!("komponen{i}") prop:checked=move||pilih.get()
                    on:change=move|ev|pilih.set(event_target_checked(&ev))/>
                {KOMPONEN[i]}
            </label>}
        }).collect_view()
    };
    view! {
        <fieldset class="gr-komponen">
            <legend>"Kelengkapan perangkat"</legend>
            <div class="gr-kemajuan">
                <progress max="12" value=move||nilai.iter().filter(|x|x.get()).count()></progress>
                <strong>{move||format!("{} / 12",nilai.iter().filter(|x|x.get()).count())}</strong>
            </div>
            <p>"Centang komponen yang sudah disiapkan. Daftar ini membantu pemeriksaan mandiri."</p>
            <div class="gr-dua">
                <div><h3>"Buku Kerja 1"</h3>{kelompok(0,4)}</div>
                <div><h3>"Buku Kerja 2"</h3>{kelompok(4,12)}</div>
            </div>
        </fieldset>
    }
    .into_any()
}

fn kolom(daftar: &[Value], lama: &Value, baru: bool) -> AnyView {
    daftar
        .iter()
        .map(|k| {
            let key = teks(&k["kunci"]);
            let mut nilai = teks(&lama["isi"][&key]);
            if baru {
                if key == "tanggal" {
                    nilai = crate::halaman::hari_ini();
                }
                if key == "kelas" {
                    nilai = param("kelas").chars().take(300).collect();
                }
            }
            if key == "kelengkapan" {
                ceklis(&nilai)
            } else {
                crate::ajuan::kolom(&Value::Null, k, nilai)
            }
        })
        .collect_view()
        .into_any()
}

pub(super) fn tampil(d: &Value, awal: &'static str) -> AnyView {
    let draft = param("draf");
    let lama = if draft.is_empty() {
        json!({"id":0,"revisi":0,"jenis":param("baru")})
    } else {
        let Some(v) = baris(&d["draf"])
            .into_iter()
            .find(|v| v["id"].as_u64() == draft.parse().ok())
        else {
            return pesan("Draf tidak tersedia. Buka kembali daftar dari menu di atas.");
        };
        v
    };
    let kunci = teks(&lama["jenis"]);
    let Some(j) = baris(&d["katalog"])
        .into_iter()
        .find(|x| x["kunci"] == kunci)
    else {
        return pesan("Jenis dokumen tidak tersedia.");
    };
    let id = lama["id"].as_i64().unwrap_or_default();
    let revisi = lama["revisi"].as_i64().unwrap_or_default();
    let simpan = Aksi::baru();

    let daftar = baris(&j["kolom"]);
    let inputs = kolom(&daftar, &lama, id == 0 && kunci == "jurnal");
    let jenis = kunci.clone();
    let catatan = j["catatan"] == true;
    let tujuan = if catatan {
        "Catat sekarang"
    } else {
        "Kirim untuk diperiksa"
    };
    let submit = move |ev: ev::SubmitEvent| {
        let kirim = ev
            .submitter()
            .and_then(|el| el.get_attribute("value"))
            .as_deref()
            == Some("kirim");
        let f = formulir(&ev);
        if kirim
            && !window()
                .confirm_with_message(if catatan {
                    "Catat dan bagikan dengan pengelola serta Kepala?"
                } else {
                    "Kirim dokumen ini untuk diperiksa?"
                })
                .unwrap_or(false)
        {
            return;
        }
        let mut data = serde_json::Map::new();
        for k in &daftar {
            let key = teks(&k["kunci"]);
            let v = if key == "kelengkapan" {
                KOMPONEN
                    .iter()
                    .enumerate()
                    .filter(|(i, _)| f.has(&format!("komponen{i}")))
                    .map(|(_, s)| *s)
                    .collect::<Vec<_>>()
                    .join("\n")
            } else {
                isi(&f, &key)
            };
            data.insert(key, json!(v));
        }
        simpan.kirim(
            "guru",
            json!({"aksi":"simpan","id":id,"revisi":revisi,"jenis":jenis,"isi":data,"kirim":kirim}),
            if kirim { HASIL } else { awal },
        );
    };
    view!{
        <div class="gr-ruang gr-editor">
            <form class="gr-box gr-form" method="post" autocomplete="off" on:submit=submit>
                <a class="gr-link" href=awal>{ikon("left")}"Kembali"</a>
                <h2>{nama(&kunci)}</h2>
                <p>{teks(&j["ringkas"])}</p>
                {inputs}
                {simpan.status()}
                <div class="gr-aksi">
                    <button type="submit" value="draf" formnovalidate class="gr-tombol" disabled=move||simpan.sibuk.get()>"Simpan draf"</button>
                    <button type="submit" value="kirim" class="btn" disabled=move||simpan.sibuk.get()>{tujuan}</button>
                </div>
            </form>
            <aside class="gr-box gr-panduan">
                <span class="gr-label">{ikon("lock")}"Privasi"</span>
                <h2>"Sebelum mengirim"</h2>
                <p>"Draf hanya terlihat oleh Anda. Setelah dikirim, pengelola dan Kepala dapat meninjau isinya."</p>
                <p>"Hindari nama murid, kontak, diagnosis, dan nilai perorangan. Gunakan tautan dengan akses terbatas."</p>
                <a class="gr-link" href=format!("/kurikulum/sop/{}/",teks(&j["sop"]))>"Lihat prosedur"{ikon("up")}</a>
                {(id>0).then(||view!{
                    <button class="gr-hapus" type="button" disabled=move||simpan.sibuk.get() on:click=move |_|{
                        if window().confirm_with_message("Hapus draf pribadi ini beserta perubahan yang belum disimpan?").unwrap_or(false){
                            simpan.kirim("guru",json!({"aksi":"hapus","id":id,"revisi":revisi}),awal);
                        }
                    }>"Hapus draf"</button>
                })}
            </aside>
        </div>
    }.into_any()
}
