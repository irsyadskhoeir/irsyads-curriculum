//! Halaman ajuan staf. Jenis, kolom, dan izin berasal dari server.
use crate::{
    api::{self, baris, formulir, isi, param, teks},
    tim::{gerbang, peran, pesan, toolbar, user, Aksi},
    visual::{ikon, kepala},
};
use leptos::{ev, prelude::*};
use serde_json::{json, Value};

const AJUAN: &str = "/kurikulum/ajuan/";
const HASIL: &str = "/kurikulum/ajuan/?id={id}&kabari=1";

pub fn halaman() -> AnyView {
    gerbang(ruang)
}
fn ruang() -> AnyView {
    let data = api::ambil("api/ajuan");
    view! {
        {toolbar()}
        {move || {
            let d = data.get();
            if d.is_null() {
                return pesan("Menyiapkan ajuan…");
            }
            if d["error"].is_string() {
                return pesan(&teks(&d["error"]));
            }
            if let Ok(id) = param("id").parse::<i64>() {
                return rincian(&d, id);
            }
            let baru = param("baru");
            if let Some(j) = jenis(&d, &baru) {
                return borang(&d, &j, None);
            }
            if !baru.is_empty() {
                return pilih_jenis(&d);
            }
            if param("b") == "kontak" && user()["role"] == "admin" {
                return kontak(&d["kontak"]);
            }
            daftar(&d)
        }}
    }
    .into_any()
}
fn jenis(d: &Value, kunci: &str) -> Option<Value> {
    baris(&d["katalog"])
        .into_iter()
        .find(|j| j["kunci"] == kunci)
}
fn nama_akun(d: &Value, id: &Value) -> String {
    let id = id
        .as_i64()
        .or_else(|| id.as_str().and_then(|s| s.parse().ok()));
    baris(&d["orang"])
        .iter()
        .find(|o| id.is_some() && o["id"].as_i64() == id)
        .map_or_else(|| "Akun tidak tersedia".into(), |o| teks(&o["name"]))
}
/// Waktu server ke tanggal dan jam WIB.
fn waktu(v: &Value) -> String {
    let ms = (v.as_f64().unwrap_or_default() + 25_200.) * 1000.;
    let s = js_sys::Date::new(&ms.into())
        .to_iso_string()
        .as_string()
        .unwrap_or_default();
    s.get(..16).unwrap_or_default().replace('T', " ")
}
fn tahap(a: &Value) -> impl IntoView {
    let t = teks(&a["tahap"]);
    let selesai = matches!(t.as_str(), "Disetujui" | "Tercatat");
    let revisi = matches!(t.as_str(), "Perlu revisi" | "Ditolak" | "Dibatalkan");
    view! { <span class="tahap" class:selesai=selesai class:revisi=revisi>{t}</span> }
}
fn boleh(a: &Value, aksi: &str) -> bool {
    baris(&a["boleh"]).iter().any(|x| x == aksi)
}
/// Rincian singkat untuk daftar: tanggal, kelas, atau isian pendek pertama.
fn ringkas(j: &Value, a: &Value) -> String {
    baris(&j["kolom"])
        .iter()
        .filter(|k| !matches!(teks(&k["bentuk"]).as_str(), "panjang" | "tautan" | "akun"))
        .map(|k| teks(&a["isi"][teks(&k["kunci"])]))
        .filter(|s| !s.is_empty())
        .take(3)
        .collect::<Vec<_>>()
        .join(" · ")
}
/// Satu baris daftar beserta teks yang dapat dicari.
fn kartu(d: &Value, a: &Value) -> (String, AnyView) {
    let j = jenis(d, &teks(&a["jenis"])).unwrap_or_default();
    let nama = teks(&j["nama"]);
    let isi = ringkas(&j, a);
    let orang = nama_akun(d, &a["pengaju"]);
    let cari = format!("{nama} {isi} {orang} {} {}", a["kode"], a["tahap"]).to_lowercase();
    let baris = view! {
        <a class="datarow" href=format!("{AJUAN}?id={}", a["id"])>
            <div>
                <strong>{nama}</strong>
                <small>{teks(&a["kode"])}" · "{isi}</small>
            </div>
            <div>
                {orang}
                <small>{waktu(&a["diubah"])}" WIB"</small>
            </div>
            {tahap(a)}
            {ikon("right")}
        </a>
    };
    (cari, baris.into_any())
}
// Hanya menyaring riwayat Ruang tim yang telah diizinkan server untuk akun aktif.
fn riwayat(kunci: &str) -> Option<(&'static str, &'static [&'static str])> {
    match kunci {
        "jadwal" => Some((
            "Izin dan perubahan jam",
            &["izin-guru", "tukar-jam", "ubah-jadwal"],
        )),
        "piket" => Some(("Catatan piket", &["piket"])),
        "jurnal" => Some(("Jurnal mengajar", &["jurnal"])),
        "klinik" => Some(("Klinik pembelajaran", &["klinik"])),
        _ => None,
    }
}
fn riwayat_tampil(d: &Value, kunci: &str) -> (Option<&'static str>, Vec<Value>) {
    let lingkup = riwayat(kunci);
    let mut semua = baris(&d["ajuan"]);
    if let Some((_, jenis)) = lingkup {
        semua.retain(|a| a["jenis"].as_str().is_some_and(|j| jenis.contains(&j)));
    }
    (lingkup.map(|(nama, _)| nama), semua)
}
fn daftar(d: &Value) -> AnyView {
    let (lingkup, semua) = riwayat_tampil(d, &param("riwayat"));
    let saya = user()["id"].clone();
    let milik = |a: &&Value| a["pengaju"] == saya;
    let hitung = [
        semua.iter().filter(|a| boleh(a, "setuju")).count(),
        semua.iter().filter(milik).count(),
        semua.len(),
    ];
    let pilihan = RwSignal::new(if lingkup.is_some() {
        2
    } else {
        usize::from(hitung[0] == 0)
    });
    let cari = RwSignal::new(String::new());
    let admin = user()["role"] == "admin";
    let d = StoredValue::new(d.clone());
    let hasil = move || {
        let q = cari.get().to_lowercase();
        let list = semua
            .iter()
            .filter(|a| match pilihan.get() {
                0 => boleh(a, "setuju"),
                1 => a["pengaju"] == saya,
                _ => true,
            })
            .filter_map(|a| {
                let (cocok, baris) = d.with_value(|d| kartu(d, a));
                cocok.contains(q.trim()).then_some(baris)
            })
            .collect::<Vec<_>>();
        if list.is_empty() {
            view! {
                <p>
                    {if q.is_empty() && pilihan.get() == 0 {
                        "Tidak ada ajuan yang menunggu keputusan Anda."
                    } else if q.is_empty() {
                        "Belum ada ajuan di sini."
                    } else {
                        "Tidak ada ajuan yang cocok."
                    }}
                </p>
            }
            .into_any()
        } else {
            list.into_any()
        }
    };
    view! {
        {kepala(
            "Layanan kurikulum",
            "Ajuan",
            "Kirim izin, permohonan, laporan, dan catatan mengajar, lalu pantau keputusannya.",
        )}
        <div class="aksi">
            <a class="btn" href=format!("{AJUAN}?baru=pilih")>"+ Buat ajuan"</a>
            {admin
                .then(|| {
                    view! {
                        <a class="garis" href=format!("{AJUAN}?b=kontak")>"Atur WhatsApp dan email"</a>
                    }
                })}
        </div>
        <section class="panel daftar">
            {lingkup.map(|judul|view!{
                <div class="aksi">
                    <h2>{judul}</h2>
                    <a class="garis" href=AJUAN>"Semua jenis ajuan"</a>
                    <a class="garis" href=crate::Halaman::Jadwal.jalur()>"Jadwal mengajar"</a>
                </div>
                <p>"Riwayat mencakup data Ruang tim yang dapat dilihat akun Anda."</p>
            })}
            <div class="filter">
                {["Perlu keputusan saya", "Kiriman saya", "Semua"]
                    .into_iter()
                    .enumerate()
                    .map(|(i, n)| {
                        view! {
                            <button
                                aria-pressed=move || (pilihan.get() == i).to_string()
                                on:click=move |_| pilihan.set(i)
                            >
                                {format!("{n} ({})", hitung[i])}
                            </button>
                        }
                    })
                    .collect_view()}
                <input
                    type="search"
                    aria-label="Cari ajuan"
                    placeholder="Cari ajuan…"
                    on:input=move |e| cari.set(event_target_value(&e))
                />
            </div>
            {hasil}
        </section>
    }
    .into_any()
}
fn pilih_jenis(d: &Value) -> AnyView {
    let katalog = baris(&d["katalog"]);
    let mut kelompok: Vec<String> = vec![];
    for j in &katalog {
        let k = teks(&j["kelompok"]);
        if !kelompok.contains(&k) {
            kelompok.push(k);
        }
    }
    view! {
        <a class="balik" href=AJUAN>{ikon("left")}"Ajuan"</a>
        {kepala("Ajuan baru", "Pilih keperluan", "Setiap pilihan membuka formulir yang sesuai.")}
        {kelompok
            .into_iter()
            .map(|k| {
                view! {
                    <h2 class="kelompok">{k.clone()}</h2>
                    <div class="tiga pilihan">
                        {katalog
                            .iter()
                            .filter(|j| j["kelompok"] == k)
                            .map(|j| {
                                view! {
                                    <a class="panel" href=format!("{AJUAN}?baru={}", teks(&j["kunci"]))>
                                        <strong>{teks(&j["nama"])}</strong>
                                        <p>{teks(&j["ringkas"])}</p>
                                    </a>
                                }
                            })
                            .collect_view()}
                    </div>
                }
            })
            .collect_view()}
    }
    .into_any()
}
/// Akun aktif selain `kecuali`.
fn opsi_akun(d: &Value, dipilih: &str, kecuali: &Value) -> Vec<AnyView> {
    baris(&d["orang"])
        .into_iter()
        .filter(|o| o["active"] == true && o["id"] != *kecuali)
        .map(|o| {
            let id = o["id"].to_string();
            view! {
                <option value=id.clone() selected=id == dipilih>
                    {teks(&o["name"])}" · "{peran(&teks(&o["role"]))}
                </option>
            }
            .into_any()
        })
        .collect()
}
fn kolom(d: &Value, k: &Value, nilai: String) -> AnyView {
    let nama = teks(&k["kunci"]);
    let wajib = k["wajib"] == true;
    let label = if wajib {
        teks(&k["label"])
    } else {
        format!("{} (opsional)", teks(&k["label"]))
    };
    let input = |tipe: &'static str, contoh: &'static str, nama: String, nilai: String| {
        view! {
            <input
                name=nama
                type=tipe
                required=wajib
                maxlength=300
                placeholder=contoh
                min=(tipe == "number").then_some("0")
                pattern=(tipe == "url").then_some("https://.*")
                prop:value=nilai
            />
        }
        .into_any()
    };
    let isian = match teks(&k["bentuk"]).as_str() {
        "panjang" => view! {
            <textarea name=nama rows=3 required=wajib maxlength=2000 prop:value=nilai />
        }
        .into_any(),
        "tanggal" => input("date", "", nama, nilai),
        "angka" => input("number", "", nama, nilai),
        "tautan" => input("url", "https://", nama, nilai),
        "akun" => view! {
            <select name=nama required=wajib>
                <option value="">"Pilih akun"</option>
                {opsi_akun(d, &nilai, &user()["id"])}
            </select>
        }
        .into_any(),
        "pilih" => view! {
            <select name=nama required=wajib>
                <option value="">"Pilih"</option>
                {baris(&k["pilihan"])
                    .into_iter()
                    .map(|p| {
                        let p = teks(&p);
                        view! { <option selected=p == nilai>{p.clone()}</option> }
                    })
                    .collect_view()}
            </select>
        }
        .into_any(),
        _ => input("text", "", nama, nilai),
    };
    view! { <label>{label}{isian}</label> }.into_any()
}
fn dasar(j: &Value) -> AnyView {
    let sop = teks(&j["sop"]);
    let f = teks(&j["formulir"]);
    view! {
        {(!sop.is_empty())
            .then(|| {
                view! { <a class="garis" href=format!("/kurikulum/sop/{sop}/")>{ikon("sop")}"Baca SOP"</a> }
            })}
        {(!f.is_empty()).then(|| crate::halaman::unduh(&format!("{f}.pdf"), &format!("Formulir {f}")))}
    }
    .into_any()
}
fn borang(d: &Value, j: &Value, lama: Option<&Value>) -> AnyView {
    let aksi = Aksi::baru();
    let kunci = teks(&j["kunci"]);
    let kolom_kunci = baris(&j["kolom"])
        .iter()
        .map(|k| teks(&k["kunci"]))
        .collect::<Vec<_>>();
    let balik = lama.map_or_else(
        || format!("{AJUAN}?baru=pilih"),
        |a| format!("{AJUAN}?id={}", a["id"]),
    );
    let sumber = StoredValue::new(lama.cloned());
    let catatan = j["catatan"] == true;
    let simpan = move |e: ev::SubmitEvent| {
        let f = formulir(&e);
        let isian = kolom_kunci
            .iter()
            .map(|k| (k.clone(), json!(isi(&f, k))))
            .collect::<serde_json::Map<_, _>>();
        match sumber.get_value() {
            Some(a) => aksi.kirim(
                &format!("ajuan/{}", a["id"]),
                json!({"aksi":"simpan","revisi":a["revisi"],"isi":isian}),
                HASIL,
            ),
            None => aksi.kirim("ajuan", json!({"jenis":kunci,"isi":isian}), HASIL),
        }
    };
    let nilai = |k: &Value| {
        lama.map_or_else(
            || param(&teks(&k["kunci"])),
            |a| teks(&a["isi"][teks(&k["kunci"])]),
        )
    };
    view! {
        <a class="balik" href=balik.clone()>{ikon("left")}"Kembali"</a>
        {kepala(&teks(&j["kelompok"]), &teks(&j["nama"]), &teks(&j["ringkas"]))}
        <div class="aksi">{dasar(j)}</div>
        <form class="panel isian editor" method="post" on:submit=simpan>
            <p class="petunjuk">
                "Tulis kode murid, bukan nama. Jangan mencantumkan diagnosis atau nilai."
            </p>
            {baris(&j["kolom"]).iter().map(|k| kolom(d, k, nilai(k))).collect_view()}
            {aksi.status()}
            <div class="aksi">
                <button class="btn" disabled=move || aksi.sibuk.get()>
                    {if catatan { "Simpan catatan" } else { "Kirim ajuan" }}
                </button>
                <a class="garis" href=balik>"Batal"</a>
            </div>
        </form>
    }
    .into_any()
}
fn sandi_url(s: &str) -> String {
    js_sys::encode_uri_component(s)
        .as_string()
        .unwrap_or_default()
}
/// Pesan hanya memuat jenis, nomor, tahap, dan tautan. Isi ajuan tidak ikut terkirim.
fn kabari(d: &Value, j: &Value, a: &Value) -> AnyView {
    let k = &d["kontak"];
    let asal = window().location().origin().unwrap_or_default();
    let tautan = format!("{asal}{AJUAN}?id={}", a["id"]);
    let judul = format!("{} {}", teks(&j["nama"]), teks(&a["kode"]));
    let pesan = format!("{judul}\nStatus: {}\n{tautan}", teks(&a["tahap"]));
    let wa = teks(&k["wa"]);
    let wa_teks = sandi_url(&pesan);
    let surat = format!(
        "mailto:{}?subject={}&body={}",
        teks(&k["email"]),
        sandi_url(&judul),
        sandi_url(&pesan.replace('\n', "\r\n"))
    );
    let tersalin = RwSignal::new(false);
    view! {
        <section class="panel call kabari">
            <h3>"Kabari lewat chat atau email"</h3>
            <p>"Pesan berisi jenis, nomor, status, dan tautan. Anda tetap menekan kirim sendiri."</p>
            <div class="aksi">
                {(!wa.is_empty())
                    .then(|| {
                        view! {
                            <a
                                class="btn"
                                target="_blank"
                                rel="noreferrer"
                                href=format!("https://wa.me/{wa}?text={wa_teks}")
                            >
                                "WhatsApp Kurikulum"
                            </a>
                        }
                    })}
                <a
                    class="garis"
                    target="_blank"
                    rel="noreferrer"
                    href=format!("https://wa.me/?text={wa_teks}")
                >
                    {if wa.is_empty() { "Kirim lewat WhatsApp" } else { "Pilih kontak WhatsApp" }}
                </a>
                <a class="garis" href=surat>"Email"</a>
                <button
                    class="garis"
                    on:click=move |_| {
                        let _ = window().navigator().clipboard().write_text(&tautan);
                        tersalin.set(true);
                    }
                >
                    {move || if tersalin.get() { "Tautan tersalin" } else { "Salin tautan" }}
                </button>
            </div>
        </section>
    }
    .into_any()
}
fn rincian(d: &Value, id: i64) -> AnyView {
    let data = api::ambil(&format!("api/ajuan/{id}"));
    let d = d.clone();
    (move || {
        let v = data.get();
        if v.is_null() {
            return pesan("Memuat ajuan…");
        }
        let a = &v["ajuan"];
        let Some(j) = jenis(&d, &teks(&a["jenis"])) else {
            return pesan(
                "Ajuan tidak dapat dibuka. Mungkin nomornya salah atau ajuan ini bukan untuk akun Anda.",
            );
        };
        if !param("edit").is_empty() && boleh(a, "simpan") {
            return borang(&d, &j, Some(a));
        }
        lembar(&d, &j, a, &v["jejak"])
    })
    .into_any()
}
fn lembar(d: &Value, j: &Value, a: &Value, jejak: &Value) -> AnyView {
    let pengaju = nama_akun(d, &a["pengaju"]);
    let sunting = boleh(a, "simpan");
    let baru = param("kabari") == "1";
    let bagikan = kabari(d, j, a);
    let isian = baris(&j["kolom"])
        .into_iter()
        .filter_map(|k| {
            let v = teks(&a["isi"][teks(&k["kunci"])]);
            (!v.is_empty()).then(|| {
                let isi = match teks(&k["bentuk"]).as_str() {
                    "akun" => nama_akun(d, &json!(v)).into_any(),
                    "tautan" => view! {
                        <a class="balik" href=v target="_blank" rel="noreferrer">
                            "Buka tautan"{ikon("up")}
                        </a>
                    }
                    .into_any(),
                    _ => v.into_any(),
                };
                view! { <dt>{teks(&k["label"])}</dt><dd class="salin">{isi}</dd> }
            })
        })
        .collect_view();
    view! {
        <a class="balik" href=AJUAN>{ikon("left")}"Ajuan"</a>
        {kepala(&teks(&a["kode"]), &teks(&j["nama"]), &format!("Diajukan oleh {pengaju}"))}
        <div class="aksi">
            {tahap(a)}
            {sunting
                .then(|| {
                    view! { <a class="btn" href=format!("{AJUAN}?id={}&edit=1", a["id"])>"Sunting"</a> }
                })}
            {dasar(j)}
            <button class="garis" on:click=move |_| { let _ = window().print(); }>"Cetak"</button>
        </div>
        {baru
            .then(|| {
                view! { <p class="panel tersimpan" role="status">"Tersimpan dengan nomor "{teks(&a["kode"])}"."</p> }
            })}
        <div class="detail">
            <div>
                <section class="panel">
                    <dl>
                        {isian}
                        {a["tugas"]
                            .is_number()
                            .then(|| {
                                view! { <dt>"Pelaksana"</dt><dd>{nama_akun(d, &a["tugas"])}</dd> }
                            })}
                    </dl>
                </section>
                {putusan(d, j, a)}
                {bagikan}
            </div>
            <aside>{jejak_ajuan(jejak)}</aside>
        </div>
    }
    .into_any()
}
fn putusan(d: &Value, j: &Value, a: &Value) -> AnyView {
    let aksi = Aksi::baru();
    let catatan = RwSignal::new(String::new());
    let tugas = RwSignal::new(None::<i64>);
    let id = a["id"].clone();
    let revisi = a["revisi"].clone();
    let memutus = boleh(a, "setuju");
    let rekan = a["tahap"] == "Menunggu rekan";
    let menunjuk = memutus && j["tugas"] == true && a["tahap"] == "Diajukan";
    let tombol = |op: &'static str, n: &'static str, utama: bool| {
        let (id, revisi) = (id.clone(), revisi.clone());
        boleh(a, op).then(|| {
            view! {
                <button
                    class=if utama { "btn" } else { "garis" }
                    disabled=move || aksi.sibuk.get()
                    on:click=move |_| {
                        let yakin = !matches!(op, "tolak" | "batal")
                            || window()
                                .confirm_with_message(&format!("{n} ajuan ini?"))
                                .unwrap_or_default();
                        if yakin {
                            let mut isi = json!(
                                {"aksi":op,"revisi":revisi,"catatan":catatan.get_untracked()}
                            );
                            if op == "setuju" {
                                isi["tugas"] = json!(tugas.get_untracked());
                            }
                            aksi.kirim(&format!("ajuan/{id}"), isi, "");
                        }
                    }
                >
                    {n}
                </button>
            }
        })
    };
    view! {
        <section class="panel isian putusan">
            <h3>{if memutus { "Keputusan Anda" } else { "Catatan" }}</h3>
            {menunjuk
                .then(|| {
                    view! {
                        <label>
                            "Tunjuk pelaksana atau guru pengganti (opsional)"
                            <select on:change=move |e| {
                                tugas.set(event_target_value(&e).parse().ok());
                            }>
                                <option value="">"Belum ditunjuk"</option>
                                {opsi_akun(d, "", &a["pengaju"])}
                            </select>
                        </label>
                    }
                })}
            <label>
                {if memutus {
                    "Alasan atau catatan. Wajib bila meminta revisi atau menolak."
                } else {
                    "Tulis komentar untuk pihak yang terkait."
                }}
                <textarea
                    rows=3
                    maxlength=1500
                    on:input=move |e| catatan.set(event_target_value(&e))
                />
            </label>
            {aksi.status()}
            <div class="aksi">
                {tombol(
                    "setuju",
                    if rekan && j["kunci"] == "tanda-tangan" {
                        "Sudah saya tanda tangani"
                    } else if rekan {
                        "Saya bersedia"
                    } else {
                        "Setujui"
                    },
                    true,
                )}
                {tombol("revisi", "Minta revisi", false)}
                {tombol("tolak", "Tolak", false)}
                {tombol("komentar", "Komentari", false)}
                {tombol("batal", "Batalkan", false)}
            </div>
        </section>
    }
    .into_any()
}
fn jejak_ajuan(jejak: &Value) -> AnyView {
    view! {
        <section class="panel riwayat">
            <h3>"Riwayat"</h3>
            {baris(jejak)
                .into_iter()
                .map(|r| {
                    view! {
                        <div>
                            <small>{waktu(&r["waktu"])}" WIB"</small>
                            <strong>{teks(&r["tindakan"])}" · "{teks(&r["nama"])}</strong>
                            <small>{peran(&teks(&r["peran"]))}" · "{teks(&r["tahap"])}</small>
                            <p>{teks(&r["catatan"])}</p>
                        </div>
                    }
                })
                .collect_view()}
        </section>
    }
    .into_any()
}
fn kontak(k: &Value) -> AnyView {
    let aksi = Aksi::baru();
    let simpan = move |e: ev::SubmitEvent| {
        let f = formulir(&e);
        aksi.kirim(
            "kontak",
            json!({"wa":isi(&f,"wa"),"email":isi(&f,"email")}),
            AJUAN,
        );
    };
    view! {
        <a class="balik" href=AJUAN>{ikon("left")}"Ajuan"</a>
        {kepala(
            "Pengaturan",
            "WhatsApp dan email tujuan",
            "Dipakai pada tombol kabari dan terlihat oleh staf yang sudah masuk.",
        )}
        <form class="panel isian editor" method="post" on:submit=simpan>
            <label>
                "Nomor WhatsApp Kurikulum"
                <input name="wa" type="tel" maxlength=24 autocomplete="off" prop:value=teks(&k["wa"]) />
            </label>
            <label>
                "Email Kurikulum"
                <input
                    name="email"
                    type="email"
                    maxlength=254
                    autocomplete="off"
                    prop:value=teks(&k["email"])
                />
            </label>
            {aksi.status()}
            <div class="aksi">
                <button class="btn" disabled=move || aksi.sibuk.get()>"Simpan"</button>
                <a class="garis" href=AJUAN>"Batal"</a>
            </div>
        </form>
    }
    .into_any()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn riwayat_menyaring_jenis_dari_data_akun() {
        let data = json!({"ajuan":[{"jenis":"izin-guru"},{"jenis":"tukar-jam"},{"jenis":"jurnal"},{"jenis":"piket"}]});
        assert_eq!(riwayat_tampil(&data, "jadwal").1.len(), 2);
        assert_eq!(
            riwayat_tampil(&data, "jurnal").1,
            vec![json!({"jenis":"jurnal"})]
        );
        assert_eq!(riwayat_tampil(&data, "klinik").1, Vec::<Value>::new());
        assert_eq!(riwayat_tampil(&data, "").1.len(), 4);
    }
}
