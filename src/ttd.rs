//! Halaman tanda tangan dokumen internal (`/kurikulum/ttd/`) dan pemeriksaan umum (`/kurikulum/cek/`).
use crate::{
    api::{self, alih, baris, formulir, isi, param, teks, Sinyal},
    visual::{ikon, kepala},
};
use gloo_net::http::Request;
use leptos::{ev, prelude::*, task::spawn_local};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::JsFuture;

const TTD: &str = "/kurikulum/ttd/";
const CEK: &str = "/kurikulum/cek/";
const MAX_PDF_BYTES: usize = 5 * 1024 * 1024;
const MAX_GARIS: usize = 40;
const MAX_TITIK: usize = 1500;
const PERINGATAN: &str = "Ini tanda tangan elektronik internal madrasah, bukan tanda tangan tersertifikasi. Dokumen yang mensyaratkan sertifikat elektronik tetap memakai penyelenggara resmi.";

const JENIS_OPSI: [(&str, &str); 5] = [
    ("surat", "Surat"),
    ("sk", "Surat keputusan"),
    ("berita-acara", "Berita acara"),
    ("laporan", "Laporan"),
    ("lainnya", "Lainnya"),
];

const POSISI_9: [(&str, f64, f64); 9] = [
    ("Kiri atas", 0.08, 0.08),
    ("Tengah atas", 0.36, 0.08),
    ("Kanan atas", 0.64, 0.08),
    ("Kiri tengah", 0.08, 0.44),
    ("Tengah", 0.36, 0.44),
    ("Kanan tengah", 0.64, 0.44),
    ("Kiri bawah", 0.08, 0.78),
    ("Tengah bawah", 0.36, 0.78),
    ("Kanan bawah", 0.64, 0.78),
];

/// Setiap baris punya sinyal sendiri, supaya mengetik tidak menggambar ulang daftar.
#[derive(Clone, Copy)]
struct BarisPenanda {
    kunci: usize,
    user_id: RwSignal<String>,
    jabatan: RwSignal<String>,
}
impl BarisPenanda {
    fn baru(kunci: usize) -> Self {
        Self {
            kunci,
            user_id: RwSignal::new(String::new()),
            jabatan: RwSignal::new(String::new()),
        }
    }
}

fn label_jenis(k: &str) -> &'static str {
    JENIS_OPSI
        .iter()
        .find(|(kode, _)| *kode == k)
        .map_or("Dokumen", |(_, nama)| *nama)
}

fn format_ukuran(byte: u64) -> String {
    if byte >= 1_048_576 {
        let sepuluh = byte.saturating_mul(10) / 1_048_576;
        format!("{}.{} MB", sepuluh / 10, sepuluh % 10)
    } else if byte >= 1024 {
        format!("{} KB", byte / 1024)
    } else {
        format!("{byte} B")
    }
}

/// Konversi timestamp Unix detik ke `YYYY-MM-DD HH:MM WIB` tanpa pembulatan float.
fn format_wib(epoch: Option<i64>) -> String {
    let Some(ts) = epoch else {
        return "—".into();
    };
    let wib = ts.saturating_add(7 * 3600);
    let hari_total = wib.div_euclid(86_400);
    let detik_hari = wib.rem_euclid(86_400);
    let jam = detik_hari / 3600;
    let menit = (detik_hari % 3600) / 60;
    let z = hari_total + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let tahun = if m <= 2 { y + 1 } else { y };
    format!("{tahun:04}-{m:02}-{d:02} {jam:02}:{menit:02} WIB")
}

fn ke_koord(rasio: f64) -> u16 {
    let v = (rasio.clamp(0.0, 1.0) * 1000.0).round();
    format!("{v:.0}").parse::<u16>().unwrap_or(0).min(1000)
}

fn total_titik(garis: &[Vec<[u16; 2]>]) -> usize {
    garis.iter().map(Vec::len).sum()
}

fn lencana_tahap(status: &str) -> impl IntoView {
    let s = status.to_owned();
    let selesai = status == "Selesai" || status == "Ditandatangani";
    let tolak = status == "Ditolak" || status == "Dibatalkan";
    let tunggu = status == "Menunggu";
    view! {
        <span class="tahap" class:selesai=selesai class:revisi=tunggu class:ttd-tolak=tolak>
            {s}
        </span>
    }
}

fn peringatan_internal() -> impl IntoView {
    view! {
        <aside class="panel ttd-peringatan" role="note">
            <strong>"Tanda tangan elektronik internal"</strong>
            <p>{PERINGATAN}</p>
        </aside>
    }
}

fn pesan_status(teks: &str) -> AnyView {
    view! {
        <p class="panel" role="status">
            {teks.to_owned()}
        </p>
    }
    .into_any()
}

async fn kirim_pdf(id: i64, bytes: &[u8], token: &str) -> Result<Value, String> {
    let url = format!("{}/api/ttd/{id}/berkas", crate::DASAR);
    let offline = "Gagal mengunggah berkas PDF. Periksa koneksi lalu coba lagi.";
    let arr = js_sys::Uint8Array::from(bytes);
    let r = Request::post(&url)
        .header("X-Ruang", "kurikulum-v1")
        .header("X-CSRF-Token", token)
        .header("Content-Type", "application/pdf")
        .body(arr)
        .map_err(|_| "Berkas tidak dapat disiapkan untuk dikirim.")?
        .send()
        .await
        .map_err(|_| offline)?;
    if r.status() == 401 {
        let _ = window().location().reload();
        return Err("Sesi berakhir.".into());
    }
    let v = r.json::<Value>().await.map_err(|_| offline)?;
    if !r.ok() {
        return Err(v["error"]
            .as_str()
            .unwrap_or("Unggah berkas PDF gagal.")
            .to_owned());
    }
    Ok(v)
}

fn ambil_berkas(ev: &ev::Event) -> Option<web_sys::File> {
    ev.target()?
        .dyn_into::<web_sys::HtmlInputElement>()
        .ok()?
        .files()?
        .get(0)
}

async fn baca_berkas(file: web_sys::File) -> Result<(String, Vec<u8>), String> {
    let nama = file.name();
    let blob: web_sys::Blob = file.into();
    let buf = JsFuture::from(blob.array_buffer())
        .await
        .map_err(|_| "Berkas tidak dapat dibaca oleh peramban.")?;
    Ok((nama, js_sys::Uint8Array::new(&buf).to_vec()))
}

fn titik_dari_pointer(ev: &ev::PointerEvent) -> Option<[u16; 2]> {
    let el = ev
        .current_target()
        .and_then(|t| t.dyn_into::<web_sys::Element>().ok())?;
    let rect = el.get_bounding_client_rect();
    if rect.width() <= 0.0 || rect.height() <= 0.0 {
        return None;
    }
    let rx = (f64::from(ev.client_x()) - rect.left()) / rect.width();
    let ry = (f64::from(ev.client_y()) - rect.top()) / rect.height();
    Some([ke_koord(rx), ke_koord(ry)])
}

/// Pintu utama `/kurikulum/ttd/` (memerlukan sesi staf).
pub fn ruang() -> AnyView {
    crate::tim::gerbang(isi_ruang)
}

fn isi_ruang() -> AnyView {
    let id = param("id").parse::<i64>().ok();
    let baru = !param("baru").is_empty();
    let muat_daftar = api::ambil("api/ttd");
    view! {
        {crate::tim::toolbar()}
        {peringatan_internal()}
        {move || {
            if let Some(doc_id) = id {
                return halaman_detail(doc_id);
            }
            let data = muat_daftar.get();
            if data.is_null() {
                return pesan_status("Memuat daftar dokumen tanda tangan…");
            }
            if data["error"].is_string() {
                return pesan_status(&teks(&data["error"]));
            }
            if baru {
                return form_buat(&data);
            }
            daftar_dokumen(&data)
        }}
    }
    .into_any()
}

fn cocok_filter(d: &Value, q: &str, t: &str) -> bool {
    if t == "giliran" && d["giliran_saya"] != true {
        return false;
    }
    if !t.is_empty() && t != "giliran" && d["tahap"] != t {
        return false;
    }
    if !q.is_empty()
        && ![&d["kode"], &d["judul"], &d["rujukan"], &d["pembuat_nama"]]
            .iter()
            .any(|v| teks(v).to_lowercase().contains(q))
    {
        return false;
    }
    true
}

fn daftar_dokumen(data: &Value) -> AnyView {
    let query = RwSignal::new(String::new());
    let tahap = RwSignal::new(String::new());
    let docs = StoredValue::new(baris(&data["dokumen"]));
    let tersaring = Memo::new(move |_| {
        let q = query.get().trim().to_lowercase();
        let t = tahap.get();
        docs.with_value(|list| {
            list.iter()
                .filter(|d| cocok_filter(d, &q, &t))
                .cloned()
                .collect::<Vec<_>>()
        })
    });
    let tunggu_saya =
        docs.with_value(|list| list.iter().filter(|d| d["giliran_saya"] == true).count());
    view! {
        {kepala(
            "Pengesahan internal",
            "Tanda tangan dokumen",
            "Unggah PDF, atur urutan penanda tangan, dan terbitkan lembar pengesahan berkode pemeriksaan.",
        )}
        <div class="aksi">
            <a class="btn" href=format!("{TTD}?baru=1")>"+ Buat dokumen baru"</a>
            <button class="garis" on:click=move |_| tahap.set("giliran".into())>
                {format!("Giliran saya ({tunggu_saya})")}
            </button>
            <a class="garis" href=CEK>"Periksa kode dokumen"</a>
        </div>
        <div class="filter">
            <div class="pencarian">
                {ikon("search")}
                <input
                    type="search"
                    placeholder="Cari kode, judul, atau rujukan…"
                    aria-label="Cari dokumen tanda tangan"
                    prop:value=move || query.get()
                    on:input=move |e| query.set(event_target_value(&e))
                />
            </div>
            <select
                aria-label="Tahap dokumen"
                prop:value=move || tahap.get()
                on:change=move |e| tahap.set(event_target_value(&e))
            >
                <option value="">"Semua tahap"</option>
                <option value="giliran">"Giliran saya"</option>
                {["Draf", "Menunggu", "Selesai", "Ditolak", "Dibatalkan"]
                    .map(|s| view! { <option value=s>{s}</option> })}
            </select>
        </div>
        <section class="panel daftar">
            <small role="status">{move || format!("{} dokumen", tersaring.with(Vec::len))}</small>
            {move || tersaring.get().iter().map(baris_dokumen).collect_view()}
            {move || tersaring.with(Vec::is_empty).then(|| view! { <p>"Belum ada dokumen yang sesuai."</p> })}
        </section>
    }
    .into_any()
}

fn baris_dokumen(d: &Value) -> impl IntoView {
    let penanda = baris(&d["penanda"]);
    let selesai = penanda
        .iter()
        .filter(|p| p["status"] == "Ditandatangani")
        .count();
    let giliran_saya = d["giliran_saya"] == true;
    let rujukan = teks(&d["rujukan"]);
    let href = format!("{TTD}?id={}", d["id"]);
    view! {
        <a class="datarow" class:ttd-giliran-row=giliran_saya href=href>
            <div>
                <small>
                    {teks(&d["kode"])}" · "{label_jenis(&teks(&d["jenis"]))}
                    {(!rujukan.is_empty()).then(|| format!(" · {rujukan}"))}
                </small>
                <strong>{teks(&d["judul"])}</strong>
                {giliran_saya.then(|| view! { <small class="ttd-sorot">"Menunggu tanda tangan Anda"</small> })}
            </div>
            <div>
                <span>{format!("{selesai}/{} penanda", penanda.len())}</span>
                <small>{format_wib(d["diubah"].as_i64())}</small>
            </div>
            {lencana_tahap(&teks(&d["tahap"]))}
            {ikon("up")}
        </a>
    }
}

fn validasi_penanda_form(rows: &[BarisPenanda]) -> Result<Vec<Value>, String> {
    let mut penanda_json = Vec::with_capacity(rows.len());
    let mut unik = Vec::with_capacity(rows.len());
    for r in rows {
        let Ok(uid) = r.user_id.get_untracked().parse::<i64>() else {
            return Err("Pilih akun aktif untuk setiap penanda tangan.".into());
        };
        if unik.contains(&uid) {
            return Err("Satu akun hanya boleh dipilih satu kali.".into());
        }
        let jab = r.jabatan.get_untracked();
        let jab = jab.trim();
        if !(2..=80).contains(&jab.chars().count()) {
            return Err("Sebutan jabatan penanda harus 2–80 huruf.".into());
        }
        unik.push(uid);
        penanda_json.push(json!({"user_id": uid, "jabatan": jab}));
    }
    Ok(penanda_json)
}

fn bagian_penanda_form(
    daftar: RwSignal<Vec<BarisPenanda>>,
    seq: RwSignal<usize>,
    pengguna: StoredValue<Vec<Value>>,
) -> impl IntoView {
    view! {
        <fieldset class="ttd-penanda-grup">
            <legend>"Urutan penanda tangan (1–6)"</legend>
            <For
                each=move || daftar.get()
                key=|b| b.kunci
                children=move |b| baris_input_penanda(b, daftar, pengguna)
            />
            <button
                type="button"
                class="garis"
                disabled=move || daftar.with(|v| v.len() >= 6)
                on:click=move |_| {
                    let k = seq.get_untracked();
                    seq.set(k + 1);
                    daftar.update(|v| {
                        if v.len() < 6 {
                            v.push(BarisPenanda::baru(k));
                        }
                    });
                }
            >
                "+ Tambah penanda tangan"
            </button>
        </fieldset>
    }
}

fn form_buat(data: &Value) -> AnyView {
    let sesi = expect_context::<Sinyal>();
    let pengguna = StoredValue::new(baris(&data["pengguna"]));
    let daftar = RwSignal::new(vec![BarisPenanda::baru(1)]);
    let seq = RwSignal::new(2_usize);
    let sibuk = RwSignal::new(false);
    let galat = RwSignal::new(String::new());

    let on_submit = move |ev: ev::SubmitEvent| {
        let f = formulir(&ev);
        if sibuk.get_untracked() {
            return;
        }
        let rows = daftar.get_untracked();
        let penanda_json = match validasi_penanda_form(&rows) {
            Ok(v) => v,
            Err(e) => {
                galat.set(e);
                return;
            }
        };
        let payload = json!({
            "judul": isi(&f, "judul"),
            "jenis": isi(&f, "jenis"),
            "rujukan": isi(&f, "rujukan"),
            "penanda": penanda_json,
        });
        sibuk.set(true);
        galat.set(String::new());
        let token = teks(&sesi.get_untracked()["csrf"]);
        spawn_local(async move {
            match api::kirim("api/ttd", Some(payload), &token).await {
                Ok(v) => alih(&format!("{TTD}?id={}", v["id"])),
                Err(e) => {
                    galat.set(e);
                    sibuk.set(false);
                }
            }
        });
    };

    view! {
        <a class="balik" href=TTD>{ikon("left")}"Daftar dokumen"</a>
        {kepala(
            "Langkah 1 dari 3",
            "Buat draf dokumen",
            "Isi rincian dokumen dan urutan penanda tangan (1 sampai 6 akun aktif). Setelah disimpan, unggah berkas PDF.",
        )}
        <form class="panel isian editor" method="post" on:submit=on_submit>
            <label>
                "Judul dokumen (3–160 huruf)"
                <input name="judul" required minlength=3 maxlength=160 placeholder="Misalnya, Surat Tugas Panitia Penilaian" />
            </label>
            <div class="duo">
                <label>
                    "Jenis dokumen"
                    <select name="jenis">
                        {JENIS_OPSI.map(|(k, n)| view! { <option value=k>{n}</option> })}
                    </select>
                </label>
                <label>
                    "Rujukan ajuan (opsional)"
                    <input name="rujukan" maxlength=40 placeholder="Misalnya, AJ-0007" />
                </label>
            </div>
            {bagian_penanda_form(daftar, seq, pengguna)}
            <div aria-live="polite" class="error">
                {move || if sibuk.get() { "Menyimpan draf…".into() } else { galat.get() }}
            </div>
            <div class="aksi">
                <button class="btn" disabled=move || sibuk.get()>"Simpan draf dan lanjut unggah PDF"</button>
                <a class="garis" href=TTD>"Batal"</a>
            </div>
        </form>
    }
    .into_any()
}

fn tombol_urutan(
    kunci: usize,
    urutan: Memo<usize>,
    daftar: RwSignal<Vec<BarisPenanda>>,
) -> impl IntoView {
    let tukar = move |a: usize, b: usize| {
        daftar.update(|v| {
            if a < v.len() && b < v.len() {
                v.swap(a, b);
            }
        });
    };
    // Di luar `view!`: tanda `>` pada atribut dibaca sebagai penutup tag.
    let di_akhir = move || urutan.get() + 1 >= daftar.with(Vec::len);
    let tunggal = move || daftar.with(Vec::len) <= 1;
    view! {
        <div class="ttd-urutan-btn">
            <button
                type="button"
                class="garis"
                disabled=move || urutan.get() == 0
                aria-label="Naikkan urutan"
                on:click=move |_| {
                    let i = urutan.get_untracked();
                    tukar(i, i.saturating_sub(1));
                }
            >
                "Naik"
            </button>
            <button
                type="button"
                class="garis"
                disabled=di_akhir
                aria-label="Turunkan urutan"
                on:click=move |_| {
                    let i = urutan.get_untracked();
                    tukar(i, i + 1);
                }
            >
                "Turun"
            </button>
            <button
                type="button"
                class="garis"
                disabled=tunggal
                aria-label="Hapus penanda"
                on:click=move |_| daftar.update(|v| v.retain(|x| x.kunci != kunci))
            >
                "Hapus"
            </button>
        </div>
    }
}

fn baris_input_penanda(
    b: BarisPenanda,
    daftar: RwSignal<Vec<BarisPenanda>>,
    pengguna: StoredValue<Vec<Value>>,
) -> impl IntoView {
    let urutan =
        Memo::new(move |_| daftar.with(|v| v.iter().position(|x| x.kunci == b.kunci).unwrap_or(0)));
    let akun = pengguna.with_value(|list| {
        list.iter()
            .map(|u| {
                let nama = format!(
                    "{} ({})",
                    teks(&u["name"]),
                    crate::tim::peran(&teks(&u["role"]))
                );
                view! { <option value=u["id"].to_string()>{nama}</option> }
            })
            .collect_view()
    });
    view! {
        <div class="ttd-penanda-item">
            <div class="sejajar">
                <strong>{move || format!("Penanda {}", urutan.get() + 1)}</strong>
                {tombol_urutan(b.kunci, urutan, daftar)}
            </div>
            <div class="duo">
                <label>
                    "Akun staf"
                    <select required on:change=move |ev| b.user_id.set(event_target_value(&ev))>
                        <option value="">"Pilih akun aktif"</option>
                        {akun}
                    </select>
                </label>
                <label>
                    "Sebutan jabatan pada dokumen"
                    <input
                        required
                        minlength=2
                        maxlength=80
                        placeholder="Misalnya, Wakil Kepala Kurikulum"
                        on:input=move |ev| b.jabatan.set(event_target_value(&ev))
                    />
                    <small>"Halaman periksa umum hanya menampilkan jabatan dalam bentuk umum."</small>
                </label>
            </div>
        </div>
    }
}

fn halaman_detail(doc_id: i64) -> AnyView {
    let data = api::ambil(&format!("api/ttd/{doc_id}"));
    let dokumen_dibuka = RwSignal::new(false);
    view! {
        <a class="balik" href=TTD>{ikon("left")}"Semua dokumen"</a>
        {move || {
            let doc = data.get();
            if doc.is_null() {
                return pesan_status("Memuat rincian dokumen…");
            }
            if doc["error"].is_string() {
                return pesan_status(&teks(&doc["error"]));
            }
            tampilan_detail(&doc, data, dokumen_dibuka)
        }}
    }
    .into_any()
}

fn tampilan_detail(doc: &Value, data_sinyal: Sinyal, dokumen_dibuka: RwSignal<bool>) -> AnyView {
    let id = doc["id"].as_i64().unwrap_or_default();
    let rev = doc["revisi"].as_i64().unwrap_or_default();
    let kode = teks(&doc["kode"]);
    let tahap = teks(&doc["tahap"]);
    let boleh_unggah = doc["boleh_unggah"] == true;
    let boleh_kirim = doc["boleh_kirim"] == true;
    let boleh_batal = doc["boleh_batal"] == true;
    let giliran_saya = doc["giliran_saya"] == true;
    let alasan = teks(&doc["alasan"]);
    let rujukan = teks(&doc["rujukan"]);

    view! {
        {kepala(
            &format!("{kode} · {} · Revisi {rev}", label_jenis(&teks(&doc["jenis"]))),
            &teks(&doc["judul"]),
            &format!(
                "Dibuat oleh {} · {}",
                teks(&doc["pembuat_nama"]),
                format_wib(doc["dibuat"].as_i64())
            ),
        )}
        <div class="aksi">
            {lencana_tahap(&tahap)}
            {(!rujukan.is_empty()).then(|| view! { <span class="status">{format!("Rujukan {rujukan}")}</span> })}
        </div>
        {(!alasan.is_empty()).then(|| view! {
            <p class="panel ttd-catatan-tolak">
                <strong>"Catatan penolakan/pembatalan: "</strong>
                {alasan}
            </p>
        })}
        <div class="detail">
            <div>
                {panel_berkas(doc, id, boleh_unggah, dokumen_dibuka, data_sinyal)}
                {(boleh_kirim || boleh_batal).then(|| panel_aksi_pembuat(id, rev, boleh_kirim, boleh_batal, data_sinyal))}
                {giliran_saya.then(|| panel_tanda_tangan(doc, id, rev, dokumen_dibuka, data_sinyal))}
                {panel_penanda(doc)}
                {(tahap != "Draf").then(|| {
                    crate::ajuan::kabari_lewat(
                        &Value::Null,
                        &format!("Tanda tangan {kode}"),
                        &tahap,
                        &format!("{TTD}?id={id}"),
                    )
                })}
            </div>
            <aside>{panel_jejak(doc)}</aside>
        </div>
    }
    .into_any()
}

fn info_berkas_akhir(akhir: &Value, id: i64, cek_kode: &str) -> impl IntoView {
    let sha = teks(&akhir["sha256"]);
    let hal = akhir["halaman"].as_u64().unwrap_or_default();
    let uk = akhir["ukuran"].as_u64().unwrap_or_default();
    let url_akhir = format!("{}/api/ttd/{id}/akhir", crate::DASAR);
    let url_cek = format!("{CEK}?k={cek_kode}");
    let cek_label = format!("Kode pemeriksaan: {cek_kode}");
    view! {
        <div class="ttd-berkas-akhir">
            <strong>"PDF bertanda tangan tersedia"</strong>
            <p>{format!("PDF akhir · {hal} halaman (termasuk lembar pengesahan) · {}", format_ukuran(uk))}</p>
            <small class="ttd-hash">{format!("SHA-256 akhir: {sha}")}</small>
            <small class="ttd-hash">{cek_label}</small>
            <div class="aksi">
                <a class="btn" href=url_akhir target="_blank" rel="noopener">
                    {ikon("download")}
                    "Unduh PDF bertanda tangan"
                </a>
                <a class="garis" href=url_cek>"Buka halaman periksa"</a>
            </div>
        </div>
    }
}

fn panel_berkas(
    doc: &Value,
    id: i64,
    boleh_unggah: bool,
    dokumen_dibuka: RwSignal<bool>,
    data_sinyal: Sinyal,
) -> impl IntoView {
    let sesi = expect_context::<Sinyal>();
    let sibuk = RwSignal::new(false);
    let galat = RwSignal::new(String::new());
    let asal = doc["asal"].clone();
    let akhir = doc["akhir"].clone();
    let cek_kode = teks(&doc["cek"]);
    let url_asal = format!("{}/api/ttd/{id}/asal", crate::DASAR);

    let on_upload = move |ev: ev::Event| {
        if sibuk.get_untracked() {
            return;
        }
        let Some(file) = ambil_berkas(&ev) else {
            return;
        };
        let token = teks(&sesi.get_untracked()["csrf"]);
        sibuk.set(true);
        galat.set(String::new());
        spawn_local(async move {
            match baca_berkas(file).await {
                Ok((_, bytes)) if bytes.len() > MAX_PDF_BYTES => {
                    galat.set("Ukuran PDF melebihi batas 5 MB.".into());
                    sibuk.set(false);
                }
                Ok((_, bytes)) if !bytes.starts_with(b"%PDF-") => {
                    galat.set("Berkas harus berupa PDF yang valid (%PDF-).".into());
                    sibuk.set(false);
                }
                Ok((_, bytes)) => match kirim_pdf(id, &bytes, &token).await {
                    Ok(baru) => {
                        data_sinyal.set(baru);
                        sibuk.set(false);
                    }
                    Err(e) => {
                        galat.set(e);
                        sibuk.set(false);
                    }
                },
                Err(e) => {
                    galat.set(e);
                    sibuk.set(false);
                }
            }
        });
    };

    view! {
        <section class="panel">
            <h3>"Berkas PDF"</h3>
            {if asal.is_object() {
                let sha = teks(&asal["sha256"]);
                let hal = asal["halaman"].as_u64().unwrap_or_default();
                let uk = asal["ukuran"].as_u64().unwrap_or_default();
                view! {
                    <div class="ttd-berkas-info">
                        <p>{format!("PDF asal · {hal} halaman · {}", format_ukuran(uk))}</p>
                        <small class="ttd-hash">{format!("SHA-256 asal: {sha}")}</small>
                        <div class="aksi">
                            <a
                                class="btn"
                                href=url_asal
                                target="_blank"
                                rel="noopener"
                                on:click=move |_| dokumen_dibuka.set(true)
                            >
                                {ikon("download")}
                                "Buka PDF asal"
                            </a>
                        </div>
                    </div>
                }
                .into_any()
            } else {
                view! { <p>"Belum ada berkas PDF yang diunggah."</p> }.into_any()
            }}
            {boleh_unggah.then(|| view! {
                <div class="ttd-unggah">
                    <label>
                        {if asal.is_object() {
                            "Ganti berkas PDF (maksimal 5 MB, 60 halaman, tidak terenkripsi)"
                        } else {
                            "Unggah berkas PDF (maksimal 5 MB, 60 halaman, tidak terenkripsi)"
                        }}
                        <input type="file" accept="application/pdf,.pdf" disabled=move || sibuk.get() on:change=on_upload />
                    </label>
                    <div aria-live="polite" class="error">
                        {move || if sibuk.get() { "Mengunggah dan memeriksa PDF…".into() } else { galat.get() }}
                    </div>
                </div>
            })}
            {akhir.is_object().then(|| info_berkas_akhir(&akhir, id, &cek_kode))}
        </section>
    }
}

fn panel_aksi_pembuat(
    id: i64,
    rev: i64,
    boleh_kirim: bool,
    boleh_batal: bool,
    data_sinyal: Sinyal,
) -> impl IntoView {
    let sesi = expect_context::<Sinyal>();
    let sibuk = RwSignal::new(false);
    let galat = RwSignal::new(String::new());
    let alasan = RwSignal::new(String::new());

    let jalankan = move |aksi: &'static str, catatan: String| {
        if sibuk.get_untracked() {
            return;
        }
        sibuk.set(true);
        galat.set(String::new());
        let token = teks(&sesi.get_untracked()["csrf"]);
        let payload = if aksi == "batal" {
            json!({"aksi": "batal", "revision": rev, "alasan": catatan})
        } else {
            json!({"aksi": "kirim", "revision": rev})
        };
        spawn_local(async move {
            match api::kirim(&format!("api/ttd/{id}"), Some(payload), &token).await {
                Ok(v) => {
                    data_sinyal.set(v);
                    sibuk.set(false);
                }
                Err(e) => {
                    galat.set(e);
                    sibuk.set(false);
                }
            }
        });
    };

    view! {
        <section class="panel">
            <h3>"Tindakan pembuat"</h3>
            <div aria-live="polite" class="error">
                {move || if sibuk.get() { "Memproses…".into() } else { galat.get() }}
            </div>
            <div class="aksi">
                {boleh_kirim.then(|| view! {
                    <button class="btn" disabled=move || sibuk.get() on:click=move |_| jalankan("kirim", String::new())>
                        "Kirim untuk ditandatangani"
                    </button>
                })}
            </div>
            {boleh_batal.then(|| view! {
                <details class="ttd-lipat">
                    <summary>"Batalkan dokumen ini"</summary>
                    <div class="isian">
                        <label>
                            "Alasan pembatalan (opsional)"
                            <input
                                maxlength=500
                                placeholder="Tuliskan alasan singkat…"
                                prop:value=move || alasan.get()
                                on:input=move |ev| alasan.set(event_target_value(&ev))
                            />
                        </label>
                        <button
                            type="button"
                            class="garis ttd-bahaya"
                            disabled=move || sibuk.get()
                            on:click=move |_| {
                                if window().confirm_with_message("Batalkan dokumen tanda tangan ini?").unwrap_or_default() {
                                    jalankan("batal", alasan.get_untracked());
                                }
                            }
                        >
                            "Konfirmasi batalkan"
                        </button>
                    </div>
                </details>
            })}
        </section>
    }
}

fn panel_penanda(doc: &Value) -> impl IntoView {
    let giliran = doc["giliran"].as_u64();
    let list = baris(&doc["penanda"]);
    view! {
        <section class="panel">
            <h3>"Urutan penanda tangan"</h3>
            <ol class="ttd-daftar-penanda">
                {list
                    .into_iter()
                    .enumerate()
                    .map(|(i, p)| {
                        let aktif = giliran.is_some() && giliran == u64::try_from(i).ok();
                        let alasan = teks(&p["alasan"]);
                        view! {
                            <li class:ttd-aktif=aktif>
                                <div class="sejajar">
                                    <div>
                                        <strong>{teks(&p["nama"])}</strong>
                                        <small>{teks(&p["jabatan"])}</small>
                                    </div>
                                    {lencana_tahap(&teks(&p["status"]))}
                                </div>
                                {aktif.then(|| view! { <small class="ttd-sorot">"Giliran saat ini"</small> })}
                                {p["waktu"].is_number().then(|| view! {
                                    <small>{format_wib(p["waktu"].as_i64())}</small>
                                })}
                                {(!alasan.is_empty()).then(|| view! { <p class="error">{alasan}</p> })}
                            </li>
                        }
                    })
                    .collect_view()}
            </ol>
        </section>
    }
}

fn panel_jejak(doc: &Value) -> impl IntoView {
    let utuh = doc["jejak_utuh"] == true;
    let logs = baris(&doc["jejak"]);
    view! {
        <section class="panel riwayat">
            <div class="sejajar">
                <h3>"Jejak aktivitas"</h3>
                <span class="tahap" class:selesai=utuh class:ttd-tolak=!utuh>
                    {if utuh { "Rantai utuh" } else { "Periksa rantai" }}
                </span>
            </div>
            {logs
                .into_iter()
                .rev()
                .map(|r| {
                    let cat = teks(&r["catatan"]);
                    view! {
                        <div>
                            <small>{format_wib(r["waktu"].as_i64())}" · "{teks(&r["aktor_nama"])}</small>
                            <strong>{teks(&r["aksi"])}</strong>
                            {(!cat.is_empty()).then(|| view! { <p>{cat}</p> })}
                        </div>
                    }
                })
                .collect_view()}
        </section>
    }
}

fn kontrol_goresan(garis: RwSignal<Vec<Vec<[u16; 2]>>>) -> impl IntoView {
    view! {
        <div class="sejajar ttd-kontrol-goresan">
            <small>
                {move || garis.with(|g| format!("{} garis · {} titik", g.len(), total_titik(g)))}
            </small>
            <div class="aksi">
                <button
                    type="button"
                    class="garis"
                    disabled=move || garis.with(Vec::is_empty)
                    on:click=move |_| {
                        garis.update(|g| {
                            g.pop();
                        });
                    }
                >
                    "Urungkan"
                </button>
                <button
                    type="button"
                    class="garis"
                    disabled=move || garis.with(Vec::is_empty)
                    on:click=move |_| garis.set(Vec::new())
                >
                    "Ulangi"
                </button>
            </div>
        </div>
    }
}

fn kotak_goresan_svg(
    garis: RwSignal<Vec<Vec<[u16; 2]>>>,
    menggambar: RwSignal<bool>,
) -> impl IntoView {
    let on_down = move |ev: ev::PointerEvent| {
        ev.prevent_default();
        let Some(pt) = titik_dari_pointer(&ev) else {
            return;
        };
        let boleh = garis.with_untracked(|g| g.len() < MAX_GARIS && total_titik(g) < MAX_TITIK);
        if !boleh {
            return;
        }
        menggambar.set(true);
        garis.update(|g| g.push(vec![pt]));
    };

    let on_move = move |ev: ev::PointerEvent| {
        if !menggambar.get_untracked() {
            return;
        }
        ev.prevent_default();
        let Some(pt) = titik_dari_pointer(&ev) else {
            return;
        };
        garis.update(|g| {
            if total_titik(g) >= MAX_TITIK {
                return;
            }
            if let Some(terakhir) = g.last_mut() {
                let dekat = terakhir
                    .last()
                    .is_some_and(|&[lx, ly]| lx.abs_diff(pt[0]) < 4 && ly.abs_diff(pt[1]) < 4);
                if !dekat {
                    terakhir.push(pt);
                }
            }
        });
    };

    let berhenti = move |_: ev::PointerEvent| {
        menggambar.set(false);
    };

    view! {
        <div class="ttd-area-goresan">
            <svg
                class="ttd-kanvas"
                viewBox="0 0 1000 420"
                preserveAspectRatio="none"
                role="application"
                aria-label="Kotak goresan tanda tangan"
                on:pointerdown=on_down
                on:pointermove=on_move
                on:pointerup=berhenti
                on:pointercancel=berhenti
                on:pointerleave=berhenti
            >
                {move || {
                    garis
                        .get()
                        .into_iter()
                        .map(|stroke| {
                            let pts = stroke
                                .iter()
                                .map(|&[x, y]| format!("{x},{:.1}", f64::from(y) * 0.42))
                                .collect::<Vec<_>>()
                                .join(" ");
                            view! {
                                <polyline
                                    points=pts
                                    fill="none"
                                    stroke="currentColor"
                                    stroke-width="2.6"
                                    stroke-linecap="round"
                                    stroke-linejoin="round"
                                    vector-effect="non-scaling-stroke"
                                />
                            }
                        })
                        .collect_view()
                }}
            </svg>
            {kontrol_goresan(garis)}
        </div>
    }
}

/// Posisi yang sudah dipakai penanda sebelumnya pada satu halaman.
fn posisi_terpakai(terpakai: &[(u32, f64, f64)], halaman: u32, i: usize) -> bool {
    let (_, x, y) = POSISI_9[i.min(8)];
    terpakai
        .iter()
        .any(|(h, px, py)| *h == halaman && (px - x).abs() < 0.279 && (py - y).abs() < 0.17)
}

fn pemilih_letak(
    jumlah_halaman: u32,
    halaman: RwSignal<u32>,
    posisi: RwSignal<usize>,
    terpakai: StoredValue<Vec<(u32, f64, f64)>>,
) -> impl IntoView {
    // Bila posisi pilihan sudah terisi, pindah ke tempat kosong terdekat dari bawah.
    Effect::new(move |_| {
        let h = halaman.get();
        let penuh = |i: usize| terpakai.with_value(|t| posisi_terpakai(t, h, i));
        if h > 0 && penuh(posisi.get()) {
            if let Some(i) = (0..9).rev().find(|i| !penuh(*i)) {
                posisi.set(i);
            }
        }
    });
    view! {
        <div class="isian ttd-letak">
            <label>
                "Letak tanda tangan"
                <select
                    prop:value=move || halaman.get().to_string()
                    on:change=move |ev| {
                        halaman.set(event_target_value(&ev).parse::<u32>().unwrap_or(0));
                    }
                >
                    <option value="0">"Lembar pengesahan (pilihan awal)"</option>
                    {(1..=jumlah_halaman)
                        .map(|n| view! { <option value=n.to_string()>{format!("Halaman {n}")}</option> })
                        .collect_view()}
                </select>
            </label>
            {move || {
                (halaman.get() > 0).then(|| view! {
                    <div>
                        <small>"Pilih posisi pada halaman:"</small>
                        <div class="ttd-kisi9" role="radiogroup" aria-label="Sembilan posisi tanda tangan">
                            {POSISI_9
                                .into_iter()
                                .enumerate()
                                .map(|(i, (label, _, _))| {
                                    view! {
                                        <button
                                            type="button"
                                            role="radio"
                                            class="garis"
                                            disabled=move || {
                                                terpakai.with_value(|t| posisi_terpakai(t, halaman.get(), i))
                                            }
                                            aria-checked=move || (posisi.get() == i).to_string()
                                            class:ttd-dipilih=move || posisi.get() == i
                                            on:click=move |_| posisi.set(i)
                                        >
                                            {label}
                                        </button>
                                    }
                                })
                                .collect_view()}
                        </div>
                    </div>
                })
            }}
        </div>
    }
}

fn bagian_tolak(
    id: i64,
    rev: i64,
    sibuk: RwSignal<bool>,
    galat: RwSignal<String>,
    data_sinyal: Sinyal,
) -> impl IntoView {
    let sesi = expect_context::<Sinyal>();
    let alasan_tolak = RwSignal::new(String::new());
    let kirim_tolak = move |_| {
        let alasan = alasan_tolak.get_untracked();
        if alasan.trim().chars().count() < 3 {
            galat.set("Tuliskan alasan penolakan minimal 3 karakter.".into());
            return;
        }
        if sibuk.get_untracked() {
            return;
        }
        sibuk.set(true);
        galat.set(String::new());
        let token = teks(&sesi.get_untracked()["csrf"]);
        let payload = json!({"aksi": "tolak", "revision": rev, "alasan": alasan});
        spawn_local(async move {
            match api::kirim(&format!("api/ttd/{id}"), Some(payload), &token).await {
                Ok(v) => {
                    data_sinyal.set(v);
                    sibuk.set(false);
                }
                Err(e) => {
                    galat.set(e);
                    sibuk.set(false);
                }
            }
        });
    };
    view! {
        <details class="ttd-lipat">
            <summary>"Tolak dokumen ini"</summary>
            <div class="isian">
                <label>
                    "Alasan penolakan (wajib)"
                    <textarea
                        rows=3
                        maxlength=500
                        placeholder="Jelaskan bagian yang perlu diperbaiki…"
                        prop:value=move || alasan_tolak.get()
                        on:input=move |ev| alasan_tolak.set(event_target_value(&ev))
                    />
                </label>
                <button
                    type="button"
                    class="garis ttd-bahaya"
                    disabled=move || sibuk.get()
                    on:click=kirim_tolak
                >
                    "Tolak dokumen"
                </button>
            </div>
        </details>
    }
}

fn input_goresan_atau_teks(
    mode_teks: RwSignal<bool>,
    garis: RwSignal<Vec<Vec<[u16; 2]>>>,
    menggambar: RwSignal<bool>,
    nama_teks: RwSignal<String>,
) -> impl IntoView {
    view! {
        <div class="aksi" role="tablist" aria-label="Cara membuat tanda tangan">
            <button
                type="button"
                role="tab"
                class="garis"
                aria-selected=move || (!mode_teks.get()).to_string()
                class:ttd-dipilih=move || !mode_teks.get()
                on:click=move |_| mode_teks.set(false)
            >
                "Gambar goresan"
            </button>
            <button
                type="button"
                role="tab"
                class="garis"
                aria-selected=move || mode_teks.get().to_string()
                class:ttd-dipilih=move || mode_teks.get()
                on:click=move |_| mode_teks.set(true)
            >
                "Ketik nama (tanpa menggambar)"
            </button>
        </div>
        {move || {
            if mode_teks.get() {
                view! {
                    <label>
                        "Ketik nama untuk tanda tangan teks"
                        <input
                            maxlength=90
                            placeholder="Ketik nama lengkap…"
                            prop:value=move || nama_teks.get()
                            on:input=move |ev| nama_teks.set(event_target_value(&ev))
                        />
                        <output class="ttd-pratinjau-teks">
                            {move || {
                                let t = nama_teks.get();
                                if t.trim().is_empty() { "Pratinjau tanda tangan teks".into() } else { t }
                            }}
                        </output>
                    </label>
                }
                .into_any()
            } else {
                kotak_goresan_svg(garis, menggambar).into_any()
            }
        }}
    }
}

fn payload_tanda(
    rev: i64,
    sha_asal: &str,
    sandi: &str,
    goresan: &Value,
    halaman: u32,
    posisi: usize,
) -> Value {
    let letak = if halaman == 0 {
        json!({"halaman": 0, "x": 0.0, "y": 0.0, "lebar": 0.25})
    } else {
        let (_, x, y) = POSISI_9[posisi.min(8)];
        json!({"halaman": halaman, "x": x, "y": y, "lebar": 0.28})
    };
    json!({
        "aksi": "tanda",
        "revision": rev,
        "sha256": sha_asal,
        "password": sandi,
        "setuju": true,
        "goresan": goresan,
        "letak": letak,
    })
}

fn bagian_konfirmasi_tanda(
    setuju: RwSignal<bool>,
    sandi: RwSignal<String>,
    sibuk: RwSignal<bool>,
    galat: RwSignal<String>,
    siap: Memo<bool>,
) -> impl IntoView {
    view! {
        <label class="cek">
            <input
                type="checkbox"
                prop:checked=move || setuju.get()
                on:change=move |ev| setuju.set(event_target_checked(&ev))
            />
            <span>"Saya telah membaca dokumen ini dan menyetujui tanda tangan elektronik internal madrasah (bukan tanda tangan tersertifikasi)."</span>
        </label>
        <label>
            "Konfirmasi kata sandi akun"
            <input
                type="password"
                autocomplete="current-password"
                maxlength=256
                placeholder="Masukkan kata sandi akun Anda"
                prop:value=move || sandi.get()
                on:input=move |ev| sandi.set(event_target_value(&ev))
            />
        </label>
        <div aria-live="polite" class="error">
            {move || if sibuk.get() { "Memeriksa sandi dan menyimpan tanda tangan…".into() } else { galat.get() }}
        </div>
        <button class="btn" disabled=move || !siap.get()>"Tanda tangani"</button>
    }
}

fn panel_tanda_tangan(
    doc: &Value,
    id: i64,
    rev: i64,
    dokumen_dibuka: RwSignal<bool>,
    data_sinyal: Sinyal,
) -> impl IntoView {
    let sesi = expect_context::<Sinyal>();
    let sha_asal = StoredValue::new(teks(&doc["asal"]["sha256"]));
    let jumlah_hal = u32::try_from(doc["asal"]["halaman"].as_u64().unwrap_or(1)).unwrap_or(1);
    let url_asal = format!("{}/api/ttd/{id}/asal", crate::DASAR);

    let terpakai = StoredValue::new(
        baris(&doc["penanda"])
            .iter()
            .filter_map(|p| {
                let l = &p["letak"];
                let h = u32::try_from(l["halaman"].as_u64()?).ok()?;
                Some((h, l["x"].as_f64()?, l["y"].as_f64()?))
            })
            .collect::<Vec<_>>(),
    );
    let mode_teks = RwSignal::new(false);
    let garis = RwSignal::new(Vec::<Vec<[u16; 2]>>::new());
    let menggambar = RwSignal::new(false);
    let nama_teks = RwSignal::new(String::new());
    let halaman = RwSignal::new(0_u32);
    let posisi = RwSignal::new(8_usize);
    let setuju = RwSignal::new(false);
    let sandi = RwSignal::new(String::new());
    let sibuk = RwSignal::new(false);
    let galat = RwSignal::new(String::new());

    let siap = Memo::new(move |_| {
        let isi_goresan = if mode_teks.get() {
            nama_teks.with(|s| s.trim().chars().count() >= 2)
        } else {
            garis.with(|g| total_titik(g) >= 2)
        };
        dokumen_dibuka.get()
            && setuju.get()
            && isi_goresan
            && !sandi.with(String::is_empty)
            && !sibuk.get()
    });

    let kirim_tanda = move |ev: ev::SubmitEvent| {
        ev.prevent_default();
        if !siap.get_untracked() {
            return;
        }
        let goresan = if mode_teks.get_untracked() {
            json!({"garis": [], "teks": nama_teks.get_untracked().trim()})
        } else {
            json!({"garis": garis.get_untracked(), "teks": ""})
        };
        let payload = payload_tanda(
            rev,
            &sha_asal.get_value(),
            &sandi.get_untracked(),
            &goresan,
            halaman.get_untracked(),
            posisi.get_untracked(),
        );
        sibuk.set(true);
        galat.set(String::new());
        let token = teks(&sesi.get_untracked()["csrf"]);
        spawn_local(async move {
            match api::kirim(&format!("api/ttd/{id}"), Some(payload), &token).await {
                Ok(v) => {
                    sandi.set(String::new());
                    data_sinyal.set(v);
                    sibuk.set(false);
                }
                Err(e) => {
                    galat.set(e);
                    sibuk.set(false);
                }
            }
        });
    };

    view! {
        <section class="panel ttd-panel-tanda">
            <h3>"Giliran Anda menandatangani"</h3>
            <div class="ttd-syarat-buka">
                <a class="garis" href=url_asal target="_blank" rel="noopener" on:click=move |_| dokumen_dibuka.set(true)>
                    {ikon("download")}
                    "1. Buka dan baca PDF asal"
                </a>
                <small role="status">
                    {move || if dokumen_dibuka.get() { "Dokumen sudah dibuka." } else { "Wajib dibuka sebelum menandatangani." }}
                </small>
            </div>
            <form class="isian" on:submit=kirim_tanda>
                {input_goresan_atau_teks(mode_teks, garis, menggambar, nama_teks)}
                {pemilih_letak(jumlah_hal, halaman, posisi, terpakai)}
                {bagian_konfirmasi_tanda(setuju, sandi, sibuk, galat, siap)}
            </form>
            {bagian_tolak(id, rev, sibuk, galat, data_sinyal)}
        </section>
    }
}

/// Halaman pemeriksaan umum `/kurikulum/cek/?k=<kode>` tanpa perlu masuk.
pub fn cek() -> AnyView {
    let awal = param("k").trim().to_ascii_lowercase();
    let kode_input = RwSignal::new(awal.clone());
    let hasil = RwSignal::new(Value::Null);
    let sibuk = RwSignal::new(false);
    let galat = RwSignal::new(String::new());

    let jalankan_cek = move |kode: String| {
        let bersih = kode.trim().to_ascii_lowercase();
        if bersih.len() != 32 || !bersih.bytes().all(|b| b.is_ascii_hexdigit()) {
            galat.set("Kode pemeriksaan harus terdiri atas 32 karakter heksadesimal.".into());
            hasil.set(Value::Null);
            return;
        }
        sibuk.set(true);
        galat.set(String::new());
        spawn_local(async move {
            match api::kirim(&format!("api/ttd/cek?k={bersih}"), None, "").await {
                Ok(v) => {
                    hasil.set(v);
                    sibuk.set(false);
                }
                Err(e) => {
                    hasil.set(Value::Null);
                    galat.set(e);
                    sibuk.set(false);
                }
            }
        });
    };

    if !awal.is_empty() {
        jalankan_cek(awal);
    }

    let on_submit = move |ev: ev::SubmitEvent| {
        ev.prevent_default();
        jalankan_cek(kode_input.get_untracked());
    };

    view! {
        {kepala(
            "Pemeriksaan umum",
            "Periksa keutuhan dokumen",
            "Cocokkan kode pemeriksaan dan hash SHA-256 berkas PDF secara langsung di peramban Anda.",
        )}
        {peringatan_internal()}
        <form class="panel isian" on:submit=on_submit>
            <label>
                "Kode pemeriksaan (32 karakter heksadesimal)"
                <input
                    name="k"
                    maxlength=32
                    placeholder="Contoh: 0123456789abcdef0123456789abcdef"
                    prop:value=move || kode_input.get()
                    on:input=move |ev| kode_input.set(event_target_value(&ev))
                />
            </label>
            <div aria-live="polite" class="error">
                {move || if sibuk.get() { "Memeriksa kode…".into() } else { galat.get() }}
            </div>
            <div class="aksi">
                <button class="btn" disabled=move || sibuk.get()>"Periksa kode"</button>
            </div>
        </form>
        {move || {
            let v = hasil.get();
            v.is_object().then(|| tampilan_hasil_cek(&v))
        }}
    }
    .into_any()
}

fn tampilan_hasil_cek(v: &Value) -> impl IntoView {
    let sha_asal = teks(&v["sha256_asal"]);
    let sha_akhir = teks(&v["sha256_akhir"]);
    let hash_lokal = RwSignal::new(String::new());
    let nama_berkas = RwSignal::new(String::new());
    let galat_berkas = RwSignal::new(String::new());

    let on_pilih = move |ev: ev::Event| {
        galat_berkas.set(String::new());
        let Some(file) = ambil_berkas(&ev) else {
            return;
        };
        spawn_local(async move {
            match baca_berkas(file).await {
                Ok((nama, bytes)) => {
                    let digest = hex::encode(Sha256::digest(&bytes));
                    nama_berkas.set(nama);
                    hash_lokal.set(digest);
                }
                Err(e) => galat_berkas.set(e),
            }
        });
    };

    let asal_cmp = StoredValue::new(sha_asal.clone());
    let akhir_cmp = StoredValue::new(sha_akhir.clone());

    view! {
        <section class="panel">
            <div class="sejajar">
                <h2>{teks(&v["kode"])}</h2>
                {lencana_tahap(&teks(&v["status"]))}
            </div>
            <dl>
                <dt>"SHA-256 berkas asal"</dt>
                <dd class="ttd-hash">{if sha_asal.is_empty() { "—".into() } else { sha_asal }}</dd>
                <dt>"SHA-256 berkas akhir"</dt>
                <dd class="ttd-hash">{if sha_akhir.is_empty() { "—".into() } else { sha_akhir }}</dd>
            </dl>
            <h3>"Daftar jabatan penanda tangan"</h3>
            <ol class="ttd-daftar-penanda">
                {baris(&v["penanda"])
                    .into_iter()
                    .map(|p| {
                        view! {
                            <li>
                                <div class="sejajar">
                                    <strong>{teks(&p["jabatan"])}</strong>
                                    {lencana_tahap(&teks(&p["status"]))}
                                </div>
                                <small>{format_wib(p["waktu"].as_i64())}</small>
                            </li>
                        }
                    })
                    .collect_view()}
            </ol>
        </section>
        <section class="panel">
            <h3>"Bandingkan berkas PDF di perangkat Anda"</h3>
            <p>"Berkas tidak diunggah ke server. SHA-256 dihitung langsung di peramban Anda."</p>
            <label class="isian">
                "Pilih berkas PDF"
                <input type="file" accept="application/pdf,.pdf" on:change=on_pilih />
            </label>
            <div class="error" aria-live="polite">{move || galat_berkas.get()}</div>
            {move || {
                let h = hash_lokal.get();
                if h.is_empty() {
                    return ().into_any();
                }
                let cocok_akhir = akhir_cmp.with_value(|a| !a.is_empty() && a.eq_ignore_ascii_case(&h));
                let cocok_asal = asal_cmp.with_value(|a| !a.is_empty() && a.eq_ignore_ascii_case(&h));
                let (kelas, pesan) = if cocok_akhir {
                    ("tahap selesai", "Cocok dengan berkas bertanda tangan (dokumen akhir).")
                } else if cocok_asal {
                    ("tahap", "Cocok dengan berkas asal sebelum lembar pengesahan.")
                } else {
                    ("tahap ttd-tolak", "Tidak cocok. Isi berkas ini berbeda dari catatan pengesahan.")
                };
                view! {
                    <div class="ttd-hasil-hash" role="status">
                        <p><strong>{nama_berkas.get()}</strong></p>
                        <span class=kelas>{pesan}</span>
                        <small class="ttd-hash">{format!("SHA-256 berkas ini: {h}")}</small>
                    </div>
                }
                .into_any()
            }}
        </section>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn format_wib_dan_ukuran() {
        assert_eq!(format_wib(Some(0)), "1970-01-01 07:00 WIB");
        assert_eq!(format_wib(Some(1_700_000_000)), "2023-11-15 05:13 WIB");
        assert_eq!(format_wib(None), "—");
        assert_eq!(format_ukuran(512), "512 B");
        assert_eq!(format_ukuran(2048), "2 KB");
        assert_eq!(format_ukuran(2 * 1_048_576), "2.0 MB");
    }

    #[test]
    fn posisi_terisi_dikunci() {
        let t = [(1, 0.64, 0.78)];
        assert!(posisi_terpakai(&t, 1, 8));
        assert!(!posisi_terpakai(&t, 1, 7));
        assert!(!posisi_terpakai(&t, 1, 5));
        assert!(!posisi_terpakai(&t, 2, 8));
    }

    #[test]
    fn konversi_koordinat_aman() {
        assert_eq!(ke_koord(-0.5), 0);
        assert_eq!(ke_koord(0.0), 0);
        assert_eq!(ke_koord(0.5), 500);
        assert_eq!(ke_koord(1.2), 1000);
    }
}
