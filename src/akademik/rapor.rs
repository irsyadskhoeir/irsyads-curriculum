use super::{baca, baris, formulir, judul_kelas, kelas, kosong, nomor, teks, Ruang};
use leptos::prelude::*;
use serde_json::{json, Value};

fn skor(v: &Value) -> String {
    v.as_u64().map_or_else(|| "—".to_owned(), |n| n.to_string())
}
pub(super) fn tampil(r: Ruang, d: &Value) -> AnyView {
    let baris_nilai = baris(&d["rapor"]);
    if baris_nilai.is_empty() {
        return kosong("Belum ada murid aktif untuk ditampilkan.");
    }
    let pilih = RwSignal::new(0_usize);
    let mapel = baris(&d["kelas"]["mapel"]);
    let judul = judul_kelas(&d["kelas"]);
    let status = teks(&d["kelas"]["tahap"]);
    let lengkap = d["lengkap"] == true;
    let resmi = status == "Disahkan";
    let keputusan = &d["keputusan"];
    let waktu = if keputusan.is_object() {
        kelas::wib(&keputusan["waktu"])
    } else {
        String::new()
    };
    let pesan = teks(&d["pesan"]);
    view!{
        <section class="ak-kotak ak-leger">
            <div class="ak-judul"><h2>"Leger nilai"</h2><span class="ak-badge">{format!("{} murid",baris_nilai.len())}</span></div>
            <p>"Nilai akhir dihitung dari rata-rata berbobot, dibulatkan ke bilangan bulat terdekat. Tanda pisah berarti ada nilai kosong atau belum ada asesmen berbobot. Pilih murid untuk membuka rapornya."</p>
            <small class="ak-petunjuk">"Geser tabel ke samping untuk melihat semua mata pelajaran."</small>
            <div class="ak-gulir" tabindex="0" role="region" aria-label="Leger per mata pelajaran">
                <table><thead><tr><th scope="col">"Murid"</th>{mapel.iter().map(|m|view!{<th scope="col">{teks(m)}</th>}).collect_view()}</tr></thead>
                <tbody>{baris_nilai.iter().enumerate().map(|(i,x)|view!{
                    <tr class:ak-aktif=move||pilih.get()==i>
                        <th scope="row"><button aria-pressed=move||(pilih.get()==i).to_string() on:click=move |_|pilih.set(i)>{teks(&x["murid"]["nama"])}</button></th>
                        {baris(&x["nilai"]).iter().map(|n|view!{<td>{skor(n)}</td>}).collect_view()}
                    </tr>
                }).collect_view()}</tbody></table>
            </div>
        </section>
        <div class="ak-dua">
            {move||lembar(r,&baris_nilai[pilih.get()],&mapel,&judul,&status,&waktu)}
            <section class="ak-kotak ak-putus">
                <h2>"Pengesahan kelas"</h2>
                {(!pesan.is_empty()).then(||view!{<p class="ak-pesan">"Catatan revisi · "{pesan}</p>})}
                {if d["kepala"]==true {
                    view!{
                        <p>"Pastikan nilai dan catatan setiap murid sesuai. Keputusan berlaku untuk seluruh kelas."</p>
                        {(!resmi).then(||view!{<button class="btn" on:click=move |_|{
                            if window().confirm_with_message("Sahkan seluruh rapor di kelas ini?").unwrap_or(false){r.kirim("sahkan",Value::Null);}
                        }>"Sahkan rapor kelas"</button>})}
                        <details class="ak-item"><summary>"Minta revisi"</summary>
                            <form autocomplete="off" on:submit=move|e|{
                                let f=formulir(&e);
                                if window().confirm_with_message("Buka kelas untuk diperbaiki? Pengesahan sebelumnya akan dibatalkan.").unwrap_or(false){r.kirim("revisi",json!(baca(&f,"alasan")));}
                            }>
                                <label>"Alasan revisi"<textarea name="alasan" required maxlength=350></textarea></label>
                                {r.tombol("Kembalikan untuk revisi")}
                            </form>
                        </details>
                    }.into_any()
                }else if r.kunci{
                    kosong(if resmi{"Rapor telah disahkan. Hanya Kepala yang dapat meminta revisi."}else{"Menunggu keputusan Kepala. Isian kelas dikunci."})
                }else if lengkap{
                    view!{<p>"Semua nilai berbobot sudah terisi. Periksa juga presensi dan catatan. Pengajuan akan mengunci data seluruh kelas."</p>
                    <button class="btn" on:click=move |_|{
                        if window().confirm_with_message("Kunci kelas dan ajukan semua rapor kepada Kepala?").unwrap_or(false){r.kirim("ajukan",Value::Null);}
                    }>"Ajukan kepada Kepala"</button>}.into_any()
                }else{kosong("Lengkapi nilai untuk setiap mapel sebelum mengajukan rapor kepada Kepala.")}}
            </section>
        </div>
    }.into_any()
}

fn lembar(r: Ruang, x: &Value, mapel: &[Value], judul: &str, status: &str, waktu: &str) -> AnyView {
    let m = &x["murid"];
    let id = nomor(&m["id"]);
    let resmi = status == "Disahkan";
    let hadir = ["Hadir", "Sakit", "Izin", "Alpa", "Terlambat"];
    view!{
        <article class="ak-kotak ak-lembar" class:ak-resmi=resmi>
            <div class="ak-judul"><img src="/kurikulum/seni/icn.png" width=52 height=52 alt="MA ICN"/><div><b>"MA Insan Cendekia Nusantara"</b><small>"Dokumen pribadi murid"</small></div></div>
            <h2>{if resmi{"Laporan hasil belajar"}else{"Pratinjau rapor"}}</h2>
            <p>{judul.to_owned()}</p>
            <h3>{teks(&m["nama"])}" · "{teks(&m["kode"])}</h3>
            <div class="ak-baris ak-kolom"><b>"Mata pelajaran"</b><b>"Nilai akhir"</b></div>
            {mapel.iter().enumerate().map(|(i,v)|view!{<div class="ak-baris"><span>{teks(v)}</span><b>{skor(&x["nilai"][i])}</b></div>}).collect_view()}
            <h3>"Rekap kehadiran dalam JP"</h3>
            <div class="ak-tags">{hadir.into_iter().enumerate().map(|(i,n)|view!{<span>{format!("{n} · {}",x["jam"][i])}</span>}).collect_view()}</div>
            {if r.kunci{
                let catatan = teks(&x["catatan"]);
                view!{<h3>"Catatan wali kelas"</h3><p>{if catatan.is_empty(){"—".to_owned()}else{catatan}}</p>}.into_any()
            }else{
                view!{<form autocomplete="off" on:submit=move|e|{
                    r.kirim("catatan",json!({"id":id,"teks":baca(&formulir(&e),"catatan")}));
                }>
                    <label>"Catatan wali kelas"<textarea maxlength=500 name="catatan" prop:value=teks(&x["catatan"])></textarea></label>
                    {r.tombol("Simpan catatan")}
                </form>}.into_any()
            }}
            <p class="ak-keputusan">{if waktu.is_empty(){status.to_owned()}else{format!("{} · {waktu}",if resmi{"Disahkan Kepala Madrasah"}else{status})}}</p>
            {resmi.then(||view!{
                <button class="btn" on:click=move |_|{
                    if window().confirm_with_message("Cetak satu rapor privat ini hanya pada perangkat tepercaya?").unwrap_or(false){let _=window().print();}
                }>"Cetak rapor terpilih"</button>
            })}
        </article>
    }.into_any()
}
