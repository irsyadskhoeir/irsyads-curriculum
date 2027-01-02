use super::{nama, Filter, BUKU, JURNAL};
use crate::ajuan::{tahap, waktu};
use crate::{
    api::{baris, formulir, isi, teks},
    visual::ikon,
};
use leptos::prelude::*;
use serde_json::Value;

fn baru(d: &Value, awal: &str) -> AnyView {
    let pilihan=baris(&d["katalog"]).into_iter().map(|j|{
        let jenis=teks(&j["kunci"]);
        let keterangan=match jenis.as_str(){
            "perangkat"=>"Perangkat ajar dan ceklis",
            "hasil-ajar"=>"Proses dan asesmen",
            "evaluasi-diri"=>"Evaluasi diri dan perbaikan",
            _=>"Materi, kehadiran, dan refleksi"
        };
        view!{<a class="gr-buat" href=format!("{awal}?baru={jenis}")>
            <span><b>{if jenis=="jurnal"{"Tulis jurnal"}else{nama(&jenis)}}</b><small>{keterangan}</small></span>
            {ikon("right")}
        </a>}
    }).collect_view();
    let draf = baris(&d["draf"]);
    view! {
        <aside class="gr-samping">
            <section class="gr-box">
                <span class="gr-label">{ikon("book")}"Buat baru"</span>
                {pilihan}
            </section>
            <section class="gr-box gr-draf">
                <div class="gr-atas"><h2>"Draf saya"</h2><b>{draf.len()}</b></div>
                {draf.is_empty().then(||view!{<p>"Draf yang Anda simpan akan muncul di sini."</p>})}
                {draf.iter().map(|v|{
                    let isi=&v["isi"];
                    let judul=["mapel","kelas","tanggal","periode","materi","refleksi","proses"]
                        .iter().find_map(|k|isi[*k].as_str().filter(|s|!s.is_empty()))
                        .map_or_else(||format!("Draf #{}",v["id"]),|s|s.chars().take(60).collect::<String>());
                    view!{<a href=format!("{awal}?draf={}",v["id"])>
                        <small>{nama(&teks(&v["jenis"]))}</small>
                        <strong>{judul}</strong>
                        <small>{waktu(&v["diubah"])}" WIB"</small>
                    </a>}
                }).collect_view()}
            </section>
        </aside>
    }
    .into_any()
}

fn cari(jurnal: bool, pengawas: bool, filter: RwSignal<Filter>) -> AnyView {
    let f = filter.get_untracked();
    view!{
        <form class="gr-cari" method="post" autocomplete="off" on:submit=move|ev|{
            let f=formulir(&ev);
            filter.set(Filter{cari:isi(&f,"cari").trim().to_owned(),bulan:isi(&f,"bulan"),tahap:isi(&f,"tahap"),
               semua:isi(&f,"lingkup")=="semua",halaman:vec![]});
        }>
            <label>"Cari catatan"<input name="cari" type="search" maxlength=80 placeholder="Kelas, mapel, atau kata kunci" prop:value=f.cari/></label>
            {if jurnal{
                view!{<label>"Bulan"<input name="bulan" type="month" prop:value=f.bulan/></label>}.into_any()
            }else{
                view!{<label>"Status"<select name="tahap">
                    <option value="">"Semua status"</option>
                    {["Diajukan","Menunggu Kepala","Perlu revisi","Disetujui","Tercatat","Ditolak","Dibatalkan"].map(|s|view!{<option selected=f.tahap==s>{s}</option>})}
                </select></label>}.into_any()
            }}
            {pengawas.then(||view!{<label>"Lingkup"<select name="lingkup">
                <option value="saya" selected=!f.semua>"Milik saya"</option>
                <option value="semua" selected=f.semua>"Semua guru"</option>
            </select></label>})}
            <button class="btn" type="submit">{ikon("search")}"Cari"</button>
            <button class="gr-link" type="button" on:click=move |_|filter.set(Filter::default())>"Atur ulang"</button>
        </form>
    }.into_any()
}

fn kartu(a: &Value, jurnal: bool, semua: bool) -> AnyView {
    let i = &a["isi"];
    let jenis = teks(&a["jenis"]);
    let judul = if jurnal {
        teks(&i["kelas"])
    } else {
        nama(&jenis).to_owned()
    };
    let tanggal = teks(&i["tanggal"]);
    let (tgl, bln) = crate::data::tanggal(&tanggal).map_or((String::new(), ""), |(_, m, d)| {
        (
            format!("{d:02}"),
            [
                "Jan", "Feb", "Mar", "Apr", "Mei", "Jun", "Jul", "Agu", "Sep", "Okt", "Nov", "Des",
            ][m - 1],
        )
    });
    let sub = if jurnal {
        [
            tanggal,
            teks(&i["sesi"]),
            i["hadir"]
                .as_str()
                .map_or_else(String::new, |s| format!("{s} hadir")),
        ]
    } else {
        [teks(&i["mapel"]), teks(&i["periode"]), String::new()]
    }
    .into_iter()
    .filter(|s| !s.is_empty())
    .collect::<Vec<_>>()
    .join(" · ");
    let url = format!("/kurikulum/ajuan/?id={}", a["id"]);
    let boleh = baris(&a["boleh"]);
    let sunting = boleh.iter().any(|v| v == "simpan");
    let tinjau = boleh.iter().any(|v| v == "setuju");
    view!{
        <article class="gr-kartu">
            <div class="gr-ikon">
                {if jurnal{view!{<b>{tgl}</b><small>{bln}</small>}.into_any()}else{ikon("book").into_any()}}
            </div>
            <div class="gr-isi">
                <div class="gr-atas"><small>{teks(&a["kode"])}{semua.then(||format!(" · {}",teks(&a["nama"])))}</small>{tahap(a)}</div>
                <h3>{judul}</h3><small>{sub}</small>
                {jurnal.then(||view!{
                    <p>{teks(&i["materi"])}</p>
                    {["tujuan","refleksi","lanjut"].into_iter().zip(["Tujuan","Refleksi","Tindak lanjut"]).filter_map(|(k,n)|{
                        i[k].as_str().map(|s|view!{<p class="gr-catatan"><strong>{n}" · "</strong>{s.to_owned()}</p>})
                    }).collect_view()}
                })}
                <div class="gr-aksi">
                    <a class="gr-link" href=url.clone()>{if tinjau{"Tinjau pengajuan"}else{"Rincian dan riwayat"}}{ikon("right")}</a>
                    {sunting.then(||view!{<a class="gr-link" href=format!("{url}&edit=1")>{if a["tahap"]=="Perlu revisi"{"Perbaiki dan ajukan ulang"}else{"Sunting"}}</a>})}
                </div>
            </div>
        </article>
    }.into_any()
}

pub(super) fn tampil(d: &Value, jurnal: bool, filter: RwSignal<Filter>) -> AnyView {
    let f = filter.get_untracked();
    let rows = baris(&d["daftar"]);
    let lanjut = d["lanjut"] == true;
    let nomor = f.halaman.len() + 1;
    let terakhir = rows
        .last()
        .and_then(|x| x["id"].as_i64())
        .unwrap_or_default();
    let judul = if jurnal {
        "Riwayat mengajar"
    } else {
        "Dokumen dan status"
    };
    let awal = if jurnal { JURNAL } else { BUKU };
    let lingkup = if f.semua {
        "Semua guru".to_owned()
    } else {
        teks(&crate::tim::user()["name"])
    };
    view!{
        <div class="gr-ruang">
            {baru(d,awal)}
            <section class="gr-box gr-riwayat">
                <div class="gr-atas"><h2>{judul}</h2>
                    {(jurnal&&!rows.is_empty()).then(||view!{<button type="button" class="gr-tombol" on:click=move |_|{
                        if window().confirm_with_message("Cetak hanya hasil halaman ini pada perangkat tepercaya?").unwrap_or(false){let _=window().print();}
                    }>"Cetak halaman"</button>})}
                </div>
                {cari(jurnal,d["pengawas"]==true,filter)}
                <p class="gr-rekap">{format!("{} · {} catatan di halaman {nomor}",lingkup,rows.len())}
                    {(!f.bulan.is_empty()).then(||format!(" · {}",f.bulan))}
                </p>
                {rows.is_empty().then(||view!{<div class="gr-kosong">
                    {ikon("list")}<h3>"Belum ada catatan yang sesuai"</h3><p>"Buat catatan pertama atau ubah penyaring pencarian."</p>
                </div>})}
                {rows.iter().map(|a|kartu(a,jurnal,f.semua)).collect_view()}
                <div class="gr-aksi">
                    {(nomor>1).then(||view!{<button class="gr-tombol" on:click=move |_|filter.update(|f|{f.halaman.pop();})>"Sebelumnya"</button>})}
                    {lanjut.then(||view!{<button class="gr-tombol" on:click=move |_|filter.update(|f|f.halaman.push(terakhir))>"Berikutnya"</button>})}
                </div>
            </section>
        </div>
    }.into_any()
}
