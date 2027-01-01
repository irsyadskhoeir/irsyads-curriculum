use super::{angka, baca, baris, formulir, isi, kosong, nomor, pilih, teks, Ruang};
use leptos::prelude::*;
use serde_json::{json, Value};

pub(super) fn buat(r: Ruang) -> impl IntoView {
    view! {
        <form class="ak-kotak" autocomplete="off" on:submit=move|e|{
            let f=formulir(&e);
            r.simpan.kirim("akademik",json!({"aksi":"buat","nama":baca(&f,"nama"),"tahun":angka(&f,"tahun"),"semester":angka(&f,"semester")}),"/kurikulum/akademik/?kelas={id}");
        }>
            <h2>"Buat kelas"</h2>
            <p>"Setiap semester memiliki daftar murid dan penugasan tersendiri."</p>
            <div class="ak-form">
                <label>"Nama kelas"<input name="nama" placeholder="X-1" maxlength=32 required/></label>
                <label>"Tahun awal"<input name="tahun" type="number" min=2000 max=2100 placeholder="2026" required/></label>
                <label>"Semester"<select name="semester"><option value="1">"Ganjil"</option><option value="2">"Genap"</option></select></label>
            </div>
            {r.tombol("Buat kelas")}
        </form>
    }
}

pub(super) fn akses(r: Ruang, d: &Value) -> AnyView {
    let mapel = baris(&d["kelas"]["mapel"])
        .iter()
        .map(teks)
        .collect::<Vec<_>>();
    let staf = baris(&d["staf"]);
    let tugas = baris(&d["tugas"]);
    view!{
        <div class="ak-dua">
            <section class="ak-kotak">
                <h2>"Penugasan kelas"</h2>
                <p>"Pilih akun yang telah mengganti sandi awal. Guru dapat mengisi presensi dan asesmen untuk mapelnya. Wali kelas mengelola daftar murid dan rapor."</p>
                <form autocomplete="off" on:submit=move|e|{
                    let f=formulir(&e);
                    r.kirim("tugas",json!({"akun":angka(&f,"akun"),"mapel":isi(&f,"mapel"),"berikan":true}));
                }>
                    <div class="ak-form">
                        <label>"Pengajar"
                            <select name="akun" required>
                                <option value="" selected disabled>"Pilih akun"</option>
                                {staf.iter().map(|s|view!{<option value=s["id"].to_string()>{format!("{} · #{}",teks(&s["nama"]),s["id"])}</option>}).collect_view()}
                            </select>
                        </label>
                        <label>"Tugas"
                            <select name="mapel"><option value="">"Wali kelas"</option>{pilih(mapel.clone(),"")}</select>
                        </label>
                    </div>
                    {r.tombol("Berikan akses")}
                </form>
                <h3>"Penugasan saat ini"</h3>
                {tugas.is_empty().then(||kosong("Belum ada penugasan untuk kelas ini."))}
                {tugas.iter().map(|t|{
                    let id=nomor(&t["akun"]);let m=teks(&t["mapel"]);
                    let nama=staf.iter().find(|s|s["id"]==id&&s["revisi"]==t["revisi"]).map_or_else(||format!("Akun #{id} · perlu ditugaskan ulang"),|s|teks(&s["nama"]));
                    let label=if m.is_empty(){"Wali kelas".to_owned()}else{m.clone()};
                    view!{
                        <div class="ak-baris"><div><b>{nama}</b><small>{label}</small></div>
                            <button class="ak-link" on:click=move |_|{
                                if window().confirm_with_message("Cabut akses ini dari kelas?").unwrap_or(false){
                                    r.kirim("tugas",json!({"akun":id,"mapel":m,"berikan":false}));
                                }
                            }>"Cabut"</button>
                        </div>
                    }
                }).collect_view()}
            </section>
            <div class="ak-tumpuk">
                <section class="ak-kotak"><h2>"Mata pelajaran"</h2>
                    <p>"Setiap mapel terdaftar harus memiliki nilai lengkap sebelum rapor diajukan."</p>
                    <div class="ak-tags">{mapel.into_iter().map(|s|view!{<span>{s}</span>}).collect_view()}</div>
                    {(!r.kunci).then(||view!{
                        <form autocomplete="off" on:submit=move|e|r.kirim("mapel",json!(baca(&formulir(&e),"nama")) )>
                            <label>"Mata pelajaran baru"<input name="nama" maxlength=60 required/></label>
                            {r.tombol("Tambah mapel")}
                        </form>
                    })}
                </section>
                {buat(r)}
            </div>
        </div>
        <details class="ak-kotak"><summary>"Riwayat perubahan kelas"</summary>
            {baris(&d["jejak"]).into_iter().map(|s|view!{
                <div class="ak-baris"><span>{teks(&s["tindakan"])}</span><small>{format!("Akun #{} · revisi {} · {}",s["aktor"],s["versi"],wib(&s["waktu"]))}</small></div>
            }).collect_view()}
        </details>
    }.into_any()
}

pub(super) fn wib(t: &Value) -> String {
    let v = js_sys::Date::new(&((t.as_f64().unwrap_or_default() + 25_200.) * 1000.).into());
    format!(
        "{:02}/{:02}/{} {:02}.{:02} WIB",
        v.get_utc_date(),
        v.get_utc_month() + 1,
        v.get_utc_full_year(),
        v.get_utc_hours(),
        v.get_utc_minutes()
    )
}

fn isian(r: Ruang, m: &Value) -> impl IntoView {
    let id = nomor(&m["id"]);
    view! {
        <form autocomplete="off" on:submit=move|e|{
            let f=formulir(&e);
            r.kirim("murid",json!({"id":id,"kode":baca(&f,"kode"),"nama":baca(&f,"nama"),"aktif":id==0||isi(&f,"aktif")=="1"}));
        }>
            <div class="ak-form">
                <label>"Kode lokal"<input name="kode" required pattern="[a-zA-Z0-9\\-]+" maxlength=20 value=teks(&m["kode"])/></label>
                <label>"Nama murid"<input name="nama" required maxlength=100 value=teks(&m["nama"])/></label>
                {(id>0).then(||view!{<label>"Status"<select name="aktif"><option value="1">"Aktif"</option><option value="0" selected=m["aktif"]==false>"Arsip"</option></select></label>})}
            </div>
            {r.tombol(if id==0{"Tambah murid"}else{"Simpan perubahan"})}
        </form>
    }
}

pub(super) fn murid(r: Ruang, d: &Value) -> AnyView {
    let daftar = baris(&d["murid"]);
    let total = daftar.iter().filter(|m| m["aktif"] == true).count();
    let edit = (r.wali || r.kelola) && !r.kunci;
    let cari = RwSignal::new(String::new());
    let arsip = RwSignal::new(false);
    view!{
        <div class="ak-dua" class:ak-penuh=!edit>
            <section class="ak-kotak">
                <div class="ak-judul"><h2>"Daftar murid"</h2><span class="ak-badge">{format!("{total} aktif")}</span></div>
                <div class="ak-form">
                    <label>"Cari dalam kelas"<input type="search" maxlength=100 autocomplete="off" placeholder="Nama atau kode lokal"
                        on:input=move|e|cari.set(event_target_value(&e).to_lowercase())/></label>
                    {(r.wali||r.kelola).then(||view!{
                        <label>"Status"<select on:change=move|e|arsip.set(event_target_value(&e)=="arsip")>
                            <option>"Aktif"</option><option value="arsip">"Arsip"</option>
                        </select></label>
                    })}
                </div>
                {move||{
                    let q=cari.get();let lama=arsip.get();
                    let hasil=daftar.iter().filter(|m|m["aktif"]!=lama&&format!("{} {}",teks(&m["kode"]),teks(&m["nama"])).to_lowercase().contains(q.trim())).collect::<Vec<_>>();
                    if hasil.is_empty(){return kosong("Tidak ada murid dengan pilihan ini.");}
                    hasil.into_iter().map(|m|{
                        let judul=view!{<span class="ak-nama"><span>{teks(&m["kode"])}</span>{teks(&m["nama"])}</span>};
                        if edit{view!{<details class="ak-item"><summary>{judul}</summary>{isian(r,m)}</details>}.into_any()}
                        else{view!{<div class="ak-baris">{judul}</div>}.into_any()}
                    }).collect_view().into_any()
                }}
            </section>
            {edit.then(||view!{
                <section class="ak-kotak">
                    <h2>"Tambah murid"</h2><p>"Gunakan kode internal madrasah. Hindari NISN, alamat, atau kontak pribadi."</p>
                    {isian(r,&Value::Null)}
                    <p>"Pilih nama untuk mengoreksi data atau memindahkannya ke arsip. Arsip menyimpan riwayat dan mengeluarkan murid dari rapor aktif."</p>
                </section>
            })}
        </div>
    }.into_any()
}
