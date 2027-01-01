use super::{angka, baca, baris, formulir, isi, kosong, nomor, pilih, teks, Ruang};
use leptos::prelude::*;
use serde_json::{json, Value};

const HADIR: [(&str, &str); 5] = [
    ("H", "Hadir"),
    ("S", "Sakit"),
    ("I", "Izin"),
    ("A", "Alpa"),
    ("T", "Terlambat"),
];

fn murid_aktif(d: &Value) -> Vec<Value> {
    baris(&d["murid"])
        .into_iter()
        .filter(|m| m["aktif"] == true)
        .collect()
}

fn daftar_mapel(d: &Value) -> Vec<String> {
    baris(&d["kelas"]["mapel"]).iter().map(teks).collect()
}

fn pengampu(r: Ruang, d: &Value, m: &str) -> bool {
    !r.kunci && baris(&d["kelas"]["ajar"]).iter().any(|v| v == m)
}

fn mapel(opsi: Vec<String>, m: RwSignal<String>) -> impl IntoView {
    view! {
        <label>"Mata pelajaran"
            <select name="mapel" required on:change=move|e|m.set(event_target_value(&e))>
                {pilih(opsi,&m.get_untracked())}
            </select>
        </label>
    }
}

pub(super) fn presensi(r: Ruang, d: &Value) -> AnyView {
    let semua = daftar_mapel(d);
    if semua.is_empty() {
        return kosong("Minta pengelola menambahkan mata pelajaran dan penugasan.");
    }
    let m = RwSignal::new(semua[0].clone());
    let saring = RwSignal::new(String::new());
    let dipilih = RwSignal::new(0);
    let data = StoredValue::new(d.clone());
    let daftar = baris(&d["presensi"]);
    view!{
        <div class="ak-dua">
            <section class="ak-kotak">
                <h2>"Pertemuan"</h2>
                <div class="ak-form">{mapel(semua,m)}
                <label>"Cari tanggal"<input type="date" on:input=move|e|saring.set(event_target_value(&e))/></label></div>
                <button class="ak-link" on:click=move |_|dipilih.set(0)>"+ Pertemuan baru"</button>
                <div class="ak-daftar">
                    {move||{
                        let tanggal=saring.get();let pel=m.get();
                        let hasil=daftar.iter().filter(|p|p["mapel"]==pel && (tanggal.is_empty()||p["tanggal"]==tanggal)).collect::<Vec<_>>();
                        if hasil.is_empty(){return kosong("Belum ada pertemuan dengan pilihan ini.");}
                        hasil.into_iter().map(|p|{
                            let id=nomor(&p["id"]);
                            let jumlah=p["status"].as_object().map_or(0,serde_json::Map::len);
                            view!{
                                <button class="ak-pilih" aria-pressed=move||(dipilih.get()==id).to_string() on:click=move |_|dipilih.set(id)>
                                    <b>{format!("{} · JP {}–{}",teks(&p["tanggal"]),p["jp"],p["sampai"])}</b>
                                    <span>{teks(&p["materi"])}</span><small>{format!("{jumlah} murid tercatat")}</small>
                                </button>
                            }
                        }).collect_view().into_any()
                    }}
                </div>
            </section>
            {move||data.with_value(|d|{
                let pel=m.get();
                let p=baris(&d["presensi"]).into_iter().find(|p|p["id"]==dipilih.get()&&p["mapel"]==pel).unwrap_or_default();
                pertemuan(r,d,&p,&pel)
            })}
        </div>
    }.into_any()
}

fn pertemuan(r: Ruang, d: &Value, p: &Value, pel: &str) -> AnyView {
    let id = nomor(&p["id"]);
    let edit = pengampu(r, d, pel);
    if id == 0 && !edit {
        return kosong("Pilih pertemuan untuk membuka presensi dalam mode baca.");
    }
    let peserta = if id == 0 {
        murid_aktif(d)
    } else {
        baris(&d["murid"])
            .into_iter()
            .filter(|m| p["status"].get(m["id"].to_string()).is_some())
            .collect()
    };
    if peserta.is_empty() {
        return kosong("Belum ada murid aktif pada kelas ini.");
    }
    let mapel = pel.to_string();
    let lama = p["status"].clone();
    let baris=peserta.into_iter().map(|m|{
        let key=m["id"].to_string();
        let value=teks(&p["status"][&key]);
        let v=RwSignal::new(value.clone());
        let opsi=HADIR.map(|(kode,nama)|view!{<option value=kode selected=kode==value>{nama}</option>});
        let item=view!{
            <label class="ak-baris">
                <span>{teks(&m["nama"])}<small>{teks(&m["kode"])}</small></span>
                <select name=key.clone() required disabled=!edit prop:value=move||v.get() on:change=move|e|v.set(event_target_value(&e))>
                    <option value="" disabled selected=value.is_empty()>"Pilih"</option>
                    {opsi}
                </select>
            </label>
        };
        (key,v,item)
    }).collect::<Vec<_>>();
    let keys = baris.iter().map(|s| s.0.clone()).collect::<Vec<_>>();
    let status = baris.iter().map(|s| s.1).collect::<Vec<_>>();
    let isian = baris.into_iter().map(|s| s.2).collect_view();
    view!{
        <form class="ak-kotak" autocomplete="off" on:submit=move |e|{
            let f=formulir(&e);
            let mut isian_status=lama.as_object().cloned().unwrap_or_default();
            for key in &keys{isian_status.insert(key.clone(),json!(isi(&f,key)));}
            r.kirim("presensi",json!({"id":id,"tanggal":isi(&f,"tanggal"),"mapel":mapel,"jp":angka(&f,"jp"),
                "sampai":angka(&f,"sampai"),"materi":baca(&f,"materi"),"status":isian_status}));
        }>
            <h2>{if id==0{"Catat presensi"}else{"Rincian presensi"}}</h2>
            <p>{pel.to_string()}</p>
            <div class="ak-form">
                <label>"Tanggal"<input name="tanggal" type="date" required disabled=!edit value=teks(&p["tanggal"])/></label>
                <label>"JP awal"<input type="number" min=1 max=20 name="jp" disabled=!edit required value=if id==0{String::new()}else{p["jp"].to_string()}/></label>
                <label>"JP akhir"<input type="number" min=1 max=20 name="sampai" disabled=!edit required value=if id==0{String::new()}else{p["sampai"].to_string()}/></label>
            </div>
            <label>"Materi atau kegiatan"<input name="materi" required disabled=!edit maxlength=180 value=teks(&p["materi"])/></label>
            {edit.then(||view!{
                <button type="button" class="ak-link" on:click=move |_|{
                    for v in &status{if v.get_untracked().is_empty(){v.set("H".to_string());}}
                }>"Tandai yang belum diisi sebagai hadir"</button>
            })}
            {isian}
            {edit.then(||r.tombol("Simpan presensi"))}
        </form>
    }.into_any()
}

pub(super) fn asesmen(r: Ruang, d: &Value) -> AnyView {
    let semua = daftar_mapel(d);
    if semua.is_empty() {
        return kosong("Minta pengelola menambahkan mata pelajaran.");
    }
    let m = RwSignal::new(semua[0].clone());
    let dipilih = RwSignal::new(0);
    let data = StoredValue::new(d.clone());
    let daftar = baris(&d["asesmen"]);
    view!{
        <div class="ak-dua">
            <div class="ak-tumpuk">
                <section class="ak-kotak">
                    <h2>"Daftar asesmen"</h2>
                    {mapel(semua,m)}
                    <button class="ak-link" on:click=move |_|dipilih.set(0)>"+ Asesmen baru"</button>
                    {move||{
                        let pel=m.get();
                        daftar.iter().filter(|a|a["mapel"]==pel).map(|a|{
                            let id=nomor(&a["id"]);
                            view!{
                                <button class="ak-pilih" aria-pressed=move||(dipilih.get()==id).to_string() on:click=move |_|dipilih.set(id)>
                                    <b>{teks(&a["judul"])}</b>
                                    <small>{format!("{} · {} · Bobot {}",teks(&a["tanggal"]),teks(&a["jenis"]),a["bobot"])}</small>
                                </button>
                            }
                        }).collect_view()
                    }}
                </section>
                {move||data.with_value(|d|bank(r,d,&m.get()))}
            </div>
            {move||data.with_value(|d|{
                let pel=m.get();
                let a=baris(&d["asesmen"]).into_iter().find(|a|a["id"]==dipilih.get()&&a["mapel"]==pel).unwrap_or_default();
                penilaian(r,d,&a,&pel)
            })}
        </div>
    }.into_any()
}

fn bank(r: Ruang, d: &Value, m: &str) -> AnyView {
    let soal = baris(&d["soal"])
        .into_iter()
        .filter(|s| s["mapel"] == m)
        .collect::<Vec<_>>();
    let edit = pengampu(r, d, m);
    if !edit && soal.is_empty() {
        return ().into_any();
    }
    view!{
        <section class="ak-kotak">
            <h2>"Bank soal"</h2>
            <p>"Pertanyaan dan pedoman penilaian hanya untuk pengampu terkait dan pengelola."</p>
            {edit.then(||view!{<details class="ak-item"><summary>"+ Tambah soal"</summary>{soal_baru(r,m,&Value::Null)}</details>})}
            {soal.iter().map(|s|view!{
                <details class="ak-item"><summary>{format!("#{} · {}",s["id"],teks(&s["topik"]))}</summary>
                    <p>{teks(&s["pertanyaan"])}</p>
                    <b>"Pedoman penilaian"</b><p>{teks(&s["kunci"])}</p>
                    {edit.then(||view!{<details><summary>"Sunting soal"</summary>{soal_baru(r,m,s)}</details>})}
                </details>
            }).collect_view()}
        </section>
    }.into_any()
}

fn soal_baru(r: Ruang, mapel: &str, s: &Value) -> impl IntoView {
    let mapel = mapel.to_owned();
    let id = nomor(&s["id"]);
    view! {
        <form autocomplete="off" on:submit=move|e|{
            let f=formulir(&e);
            r.kirim("soal",json!({"id":id,"mapel":mapel,"topik":baca(&f,"topik"),"pertanyaan":baca(&f,"pertanyaan"),"kunci":baca(&f,"kunci")}));
        }>
            <label>"Topik"<input name="topik" maxlength=100 required value=teks(&s["topik"])/></label>
            <label>"Pertanyaan"<textarea name="pertanyaan" maxlength=2000 required prop:value=teks(&s["pertanyaan"])></textarea></label>
            <label>"Kunci atau rubrik"<textarea name="kunci" maxlength=1000 required prop:value=teks(&s["kunci"])></textarea></label>
            {r.tombol("Simpan soal")}
        </form>
    }
}

fn penilaian(r: Ruang, d: &Value, a: &Value, pel: &str) -> AnyView {
    let id = nomor(&a["id"]);
    let edit = pengampu(r, d, pel);
    if id == 0 && !edit {
        return kosong("Pilih asesmen untuk meninjau nilai yang sudah dicatat.");
    }
    let murid = murid_aktif(d);
    if murid.is_empty() {
        return kosong("Tambahkan murid aktif sebelum mencatat nilai.");
    }
    let peserta = murid
        .iter()
        .map(|m| m["id"].to_string())
        .collect::<Vec<_>>();
    let mapel = pel.to_owned();
    let bank = baris(&d["soal"])
        .into_iter()
        .filter(|s| s["mapel"] == pel)
        .collect::<Vec<_>>();
    let jenis = ["Formatif", "Sumatif", "Praktik", "Projek"]
        .map(str::to_string)
        .to_vec();
    view!{
        <form class="ak-kotak" autocomplete="off" on:submit=move |e|{
            let f=formulir(&e);
            let mut nilai=serde_json::Map::new();
            for k in &peserta{nilai.insert(k.clone(),json!(isi(&f,k).parse::<u64>().ok()));}
            let soal=f.get_all("soal").iter().filter_map(|v|v.as_string()?.parse::<u32>().ok()).collect::<Vec<_>>();
            r.kirim("asesmen",json!({"id":id,"mapel":mapel,"judul":baca(&f,"judul"),"tanggal":isi(&f,"tanggal"),
                "jenis":isi(&f,"jenis"),"bobot":angka(&f,"bobot"),"soal":soal,"nilai":nilai}));
        }>
            <h2>{if id==0{"Buat asesmen"}else{"Rincian asesmen"}}</h2><p>{pel.to_string()}</p>
            <label>"Judul asesmen"<input name="judul" disabled=!edit required maxlength=120 value=teks(&a["judul"])/></label>
            <div class="ak-form">
                <label>"Tanggal"<input name="tanggal" type="date" disabled=!edit required value=teks(&a["tanggal"])/></label>
                <label>"Jenis"<select name="jenis" disabled=!edit>{pilih(jenis,&teks(&a["jenis"]))}</select></label>
                <label>"Bobot"<input name="bobot" type="number" min=0 max=100 required disabled=!edit value=if id==0{"1".to_string()}else{a["bobot"].to_string()}/></label>
            </div>
            <p>"Bobot 0 untuk latihan di luar rapor. Bobot 2 berpengaruh dua kali bobot 1."</p>
            {(!bank.is_empty()).then(||view!{
                <details class="ak-item"><summary>"Pilih soal dari bank"</summary>
                    {bank.iter().map(|s|{
                        let cek=baris(&a["soal"]).contains(&s["id"]);
                        view!{<label class="ak-cek"><input name="soal" type="checkbox" checked=cek disabled=!edit value=s["id"].to_string()/>{format!("#{} · {}",s["id"],teks(&s["topik"]))}</label>}
                    }).collect_view()}
                </details>
            })}
            <h3>"Nilai murid"</h3>
            <p>"Gunakan angka bulat 0–100. Biarkan kosong jika belum dinilai."</p>
            {murid.iter().map(|x|{
                let key=x["id"].to_string();
                let skor=a["nilai"][&key].as_u64().map_or_else(String::new,|n|n.to_string());
                view!{
                    <label class="ak-baris"><span>{teks(&x["nama"])}<small>{teks(&x["kode"])}</small></span>
                        <input type="number" name=key min=0 max=100 disabled=!edit value=skor placeholder="—"/>
                    </label>
                }
            }).collect_view()}
            {edit.then(||r.tombol("Simpan asesmen"))}
        </form>
    }.into_any()
}
