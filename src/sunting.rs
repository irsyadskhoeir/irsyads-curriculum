//! Tempat menyunting kalender dan SOP.
//!
//! Draf tinggal di browser penyunting. Yang bisa menayangkan hanya pemilik akses tulis repo:
//! hasilnya disalin ke berkas di GitHub, dan situs membaca berkas itu.
use leptos::{ev, prelude::*, task::spawn_local};
use wasm_bindgen_futures::JsFuture;

use crate::{
    data::{
        Bagian, BukuSop, Dokumen, Isi, Jenis, Kalender, Kegiatan, Kepastian, Langkah, Sop, Status,
    },
    halaman::hari_ini,
    muat::{muat, terbaru, Muatan, REPO},
};

fn gudang() -> Option<web_sys::Storage> {
    window().local_storage().ok().flatten()
}

fn kunci(berkas: &str) -> (String, String) {
    (
        format!("kurikulum-draf:{berkas}"),
        format!("kurikulum-dasar:{berkas}"),
    )
}

/// Draf dan isi GitHub saat draf itu dimulai. Draf boleh belum lolos pemeriksaan.
fn baca_draf<T: Isi>(berkas: &str) -> Option<(T, String)> {
    let (draf, dasar) = kunci(berkas);
    let gudang = gudang()?;
    let isi = serde_json::from_str(&gudang.get_item(&draf).ok()??).ok()?;
    Some((
        isi,
        gudang.get_item(&dasar).ok().flatten().unwrap_or_default(),
    ))
}

fn simpan_draf<T: Isi>(berkas: &str, isi: &T, dasar: &str) -> bool {
    let (draf, kunci_dasar) = kunci(berkas);
    let Some(gudang) = gudang() else { return false };
    let Ok(teks) = serde_json::to_string(isi) else {
        return false;
    };
    gudang.set_item(&draf, &teks).is_ok() && gudang.set_item(&kunci_dasar, dasar).is_ok()
}

fn buang_draf(berkas: &str) {
    let (draf, dasar) = kunci(berkas);
    if let Some(gudang) = gudang() {
        let _ = gudang.remove_item(&draf);
        let _ = gudang.remove_item(&dasar);
    }
}

#[component]
pub(crate) fn Sunting() -> impl IntoView {
    let buku = muat::<BukuSop>("sop.json".into());
    let pilih = RwSignal::new("kalender".to_string());
    // SOP yang baru ditambahkan di draf daftar ikut bisa dipilih.
    let dokumen = move || {
        pilih.track();
        match (baca_draf::<BukuSop>("sop.json"), buku.get()) {
            (Some((draf, _)), _) => draf.dokumen,
            (None, Muatan::Ada(b)) => b.dokumen,
            _ => Vec::new(),
        }
    };
    view! {
        <h1>"Sunting isi"</h1>
        <p class="pengantar">"Ubah kalender dan SOP di sini, lalu simpan hasilnya ke GitHub. Draf hanya ada di browser ini sampai Anda menyimpannya."</p>
        <label class="isian"><span>"Berkas"</span>
            <select on:change=move |e| pilih.set(event_target_value(&e))>
                <option value="kalender">"Kalender akademik"</option>
                <option value="daftar">"Daftar isi buku SOP"</option>
                {move || dokumen().into_iter().map(|d| view! {
                    <option value=d.kode.clone() selected=pilih.get_untracked() == d.kode>{d.kode.to_uppercase()}" "{d.judul}</option>
                }).collect_view()}
            </select></label>
        {move || match pilih.get().as_str() {
            "kalender" => meja("kalender.json".into(), None, form_kalender),
            "daftar" => meja("sop.json".into(), None, form_daftar),
            kode => meja(format!("sop/{kode}.json"), Some(Dokumen::default()), form_dokumen),
        }}
    }
}

/// Memuat satu berkas, lalu membuka formulirnya. `baru` dipakai bila berkas belum ada di GitHub.
fn meja<T: Isi>(berkas: String, baru: Option<T>, formulir: fn(RwSignal<T>) -> AnyView) -> AnyView {
    let siap = RwSignal::new(None::<Option<(T, String, String)>>);
    let ulang = RwSignal::new(0_u32);
    let nama = berkas.clone();
    Effect::new(move |_| {
        ulang.track();
        let (berkas, baru) = (nama.clone(), baru.clone());
        spawn_local(async move {
            let Some(jawaban) = terbaru(&berkas).await else {
                siap.try_set(Some(None));
                return;
            };
            // Formulir kosong hanya untuk berkas yang memang belum ada di GitHub.
            let asli = jawaban.as_deref().map_or(baru, |t| T::baca(t).ok());
            let kini = jawaban.unwrap_or_default();
            let hasil = match baca_draf::<T>(&berkas) {
                // Draf yang sudah sama dengan GitHub berarti sudah tersimpan.
                Some((draf, _)) if Some(&draf) == asli.as_ref() => {
                    buang_draf(&berkas);
                    Some((draf, kini.clone(), kini))
                }
                Some((draf, dasar)) => Some((draf, dasar, kini)),
                None => asli.map(|isi| (isi, kini.clone(), kini)),
            };
            siap.try_set(Some(hasil));
        });
    });
    (move || match siap.get() {
        None => view! { <p class="kabar" role="status">"Memuat…"</p> }.into_any(),
        Some(None) => view! { <p class="kabar" role="alert">"Berkas belum bisa diambil dari GitHub. Periksa sambungan internet, lalu muat ulang halaman."</p> }.into_any(),
        Some(Some((isi, dasar, kini))) => {
            let berkas = berkas.clone();
            view! { <Penyunting berkas isi dasar kini formulir ulang/> }.into_any()
        }
    }).into_any()
}

#[component]
fn Penyunting<T: Isi>(
    berkas: String,
    isi: T,
    dasar: String,
    kini: String,
    formulir: fn(RwSignal<T>) -> AnyView,
    ulang: RwSignal<u32>,
) -> impl IntoView {
    let awal = isi.clone();
    let isi = RwSignal::new(isi);
    let kabar = RwSignal::new(String::new());
    let ada_draf = RwSignal::new(baca_draf::<T>(&berkas).is_some());
    let bentrok = !kini.is_empty() && dasar != kini;
    let belum_ada = kini.is_empty();
    {
        let berkas = berkas.clone();
        Effect::new(move |_| {
            isi.with(|x| {
                if *x == awal && !ada_draf.get_untracked() {
                    return;
                }
                if simpan_draf(&berkas, x, &dasar) {
                    ada_draf.set(true);
                } else {
                    kabar.set("Browser ini tidak bisa menyimpan draf. Salin hasilnya sebelum menutup halaman.".into());
                }
            });
        });
    }
    let hasil = Memo::new(move |_| isi.with(Isi::tulis));
    let salin = move |_| {
        let Ok(teks) = hasil.get_untracked() else {
            return;
        };
        spawn_local(async move {
            let berhasil = JsFuture::from(window().navigator().clipboard().write_text(&teks))
                .await
                .is_ok();
            kabar.try_set(if berhasil {
                "Isi berkas sudah disalin. Buka berkasnya di GitHub, ganti seluruh isinya, lalu pilih Commit changes.".into()
            } else {
                "Browser menolak penyalinan. Buka \"Lihat isi berkas\" dan salin sendiri.".into()
            });
        });
    };
    let github = if belum_ada {
        let nama = berkas.rsplit('/').next().unwrap_or_default();
        format!("{REPO}/new/main/content/sop?filename={nama}")
    } else {
        format!("{REPO}/edit/main/content/{berkas}")
    };
    let buang = move |_| {
        if window()
            .confirm_with_message("Buang draf ini dan kembali ke isi GitHub?")
            .unwrap_or(false)
        {
            buang_draf(&berkas);
            ulang.update(|n| *n += 1);
        }
    };
    view! {
        {bentrok.then(|| view! { <p class="catatan" role="alert">"Berkas di GitHub berubah sejak draf ini dimulai. Menyimpan draf akan menimpa perubahan itu. Bandingkan dulu, atau buang draf dan mulai dari isi terbaru."</p> })}
        <section class="simpan" aria-label="Simpan">
            <p role="status">{move || match hasil.get() {
                Err(salah) => salah,
                Ok(_) if ada_draf.get() => "Draf tersimpan di browser ini dan belum tayang.".into(),
                Ok(_) => "Belum ada perubahan.".into(),
            }}</p>
            <div class="aksi">
                <button type="button" class="utama" disabled=move || hasil.get().is_err() on:click=salin>"Salin isi berkas"</button>
                <a class="tombol" href=github target="_blank" rel="noopener">{if belum_ada { "Buat berkas di GitHub" } else { "Buka berkas di GitHub" }}</a>
                <button type="button" disabled=move || !ada_draf.get() on:click=buang>"Buang draf"</button>
            </div>
            <p role="status">{kabar}</p>
            <p class="sumber">"Setelah disimpan di GitHub, isi baru tayang dalam sekitar lima menit."</p>
            <details><summary>"Lihat isi berkas"</summary>
                <textarea readonly rows="10" aria-label="Isi berkas" prop:value=move || hasil.get().unwrap_or_default()></textarea></details>
        </section>
        {formulir(isi)}
    }
}

fn isian(
    label: &'static str,
    jenis: &'static str,
    nilai: String,
    ubah: impl Fn(String) + 'static,
) -> impl IntoView {
    view! { <label class="isian"><span>{label}</span><input type=jenis value=nilai on:input=move |e| ubah(event_target_value(&e))/></label> }
}

fn area(label: &'static str, nilai: &str, ubah: impl Fn(String) + 'static) -> impl IntoView {
    let baris = nilai.lines().count().clamp(2, 12).to_string();
    let nilai = nilai.to_string();
    view! { <label class="isian lebar"><span>{label}</span><textarea rows=baris prop:value=nilai on:input=move |e| ubah(event_target_value(&e))></textarea></label> }
}

fn pilihan<P: Copy + PartialEq + 'static>(
    label: &'static str,
    semua: &'static [P],
    nama: fn(P) -> &'static str,
    nilai: P,
    ubah: impl Fn(P) + 'static,
) -> impl IntoView {
    let ganti = move |e: ev::Event| {
        if let Some(p) = event_target_value(&e)
            .parse::<usize>()
            .ok()
            .and_then(|i| semua.get(i))
        {
            ubah(*p);
        }
    };
    view! { <label class="isian"><span>{label}</span><select on:change=ganti>
        {semua.iter().enumerate().map(|(i, p)| view! { <option value=i.to_string() selected=*p == nilai>{nama(*p)}</option> }).collect_view()}
    </select></label> }
}

fn baris_teks(teks: &str) -> Vec<String> {
    teks.lines()
        .map(str::trim)
        .filter(|b| !b.is_empty())
        .map(Into::into)
        .collect()
}

/// Daftar baris yang bisa ditambah, dipindah, dan dihapus. Hanya perubahan susunan yang
/// menggambar ulang daftar, jadi kursor tidak lompat saat mengetik.
fn daftar<T: Isi, B: Clone + Send + Sync + 'static>(
    isi: RwSignal<T>,
    ambil: fn(&mut T) -> &mut Vec<B>,
    judul: fn(&B) -> String,
    kolom: fn(RwSignal<T>, usize, B) -> AnyView,
    tambah: (&'static str, fn() -> B),
    pindah: bool,
) -> AnyView {
    let susun = RwSignal::new(0_u32);
    let buka = RwSignal::new(None::<usize>);
    let cari = RwSignal::new(String::new());
    let semua = move || ambil(&mut isi.get()).clone();
    let atur = move |i: Option<usize>, ubah: &dyn Fn(&mut Vec<B>)| {
        isi.update(|x| ubah(ambil(x)));
        buka.set(i);
        susun.update(|n| *n += 1);
    };
    let satu = move |(i, b): (usize, B), jumlah: usize| {
        let nama = move || semua().get(i).map(judul);
        view! {
            <details class="baris" open=buka.get_untracked() == Some(i)>
                <summary>{nama}</summary>
                <div class="kolom">{kolom(isi, i, b)}</div>
                <div class="aksi">
                    {pindah.then(|| view! {
                        <button type="button" disabled=i == 0 on:click=move |_| atur(Some(i - 1), &|v| v.swap(i, i - 1))>"Naikkan"</button>
                        <button type="button" disabled=i + 1 == jumlah on:click=move |_| atur(Some(i + 1), &|v| v.swap(i, i + 1))>"Turunkan"</button>
                    })}
                    <button type="button" on:click=move |_| atur(None, &|v| { v.remove(i); })>"Hapus"</button>
                </div>
            </details>
        }
    };
    let (label, baru) = tambah;
    view! {
        <div class="alat">
            <label class="isian"><span>"Cari di daftar ini"</span><input type="search" on:input=move |e| cari.set(event_target_value(&e))/></label>
            <button type="button" on:click=move |_| { let i = ambil(&mut isi.get_untracked()).len(); cari.set(String::new()); atur(Some(i), &|v| v.push(baru())); }>{label}</button>
        </div>
        {move || {
            susun.track();
            let kata = cari.get().to_lowercase();
            let isi_kini = ambil(&mut isi.get_untracked()).clone();
            let jumlah = isi_kini.len();
            isi_kini.into_iter().enumerate()
                .filter(|(i, b)| buka.get_untracked() == Some(*i) || judul(b).to_lowercase().contains(kata.trim()))
                .map(|b| satu(b, jumlah)).collect_view()
        }}
    }.into_any()
}

fn form_kalender(isi: RwSignal<Kalender>) -> AnyView {
    let k = isi.get_untracked();
    view! {
        <h2>"Tentang kalender"</h2>
        <div class="kolom">
            {isian("Tahun pelajaran", "text", k.tahun, move |v| isi.update(|x| x.tahun = v))}
            {pilihan("Status", &Status::SEMUA, Status::label, k.status, move |v| isi.update(|x| x.status = v))}
            {isian("Versi", "text", k.versi, move |v| isi.update(|x| x.versi = v))}
            {isian("Sumber", "text", k.sumber, move |v| isi.update(|x| x.sumber = v))}
        </div>
        <h2>"Kegiatan"</h2>
        {daftar(isi, |x| &mut x.kegiatan, |e| format!("{} · {}", crate::data::rentang(&e.mulai, &e.selesai), e.judul), |isi, i, e: Kegiatan| view! {
            {isian("Mulai", "date", e.mulai, move |v| isi.update(|x| x.kegiatan[i].mulai = v))}
            {isian("Selesai", "date", e.selesai, move |v| isi.update(|x| x.kegiatan[i].selesai = v))}
            {isian("Judul", "text", e.judul, move |v| isi.update(|x| x.kegiatan[i].judul = v))}
            {pilihan("Jenis", &Jenis::SEMUA, Jenis::label, e.jenis, move |v| isi.update(|x| x.kegiatan[i].jenis = v))}
            {pilihan("Kepastian", &Kepastian::SEMUA, Kepastian::label, e.kepastian, move |v| isi.update(|x| x.kegiatan[i].kepastian = v))}
            {area("Keterangan", &e.catatan, move |v| isi.update(|x| x.kegiatan[i].catatan = v.trim().into()))}
        }.into_any(), ("Tambah kegiatan", || Kegiatan {
            mulai: hari_ini(), selesai: hari_ini(), judul: String::new(),
            jenis: Jenis::Kegiatan, kepastian: Kepastian::Rencana, catatan: String::new(),
        }), false)}
    }.into_any()
}

fn form_daftar(isi: RwSignal<BukuSop>) -> AnyView {
    let b = isi.get_untracked();
    view! {
        <h2>"Tentang buku"</h2>
        <div class="kolom">
            {isian("Judul", "text", b.judul, move |v| isi.update(|x| x.judul = v))}
            {pilihan("Status", &Status::SEMUA, Status::label, b.status, move |v| isi.update(|x| x.status = v))}
            {isian("Versi", "text", b.versi, move |v| isi.update(|x| x.versi = v))}
        </div>
        <h2>"Dokumen"</h2>
        <p>"Untuk SOP baru: tambahkan di sini, pilih kodenya di bagian Berkas, simpan isinya ke GitHub, lalu simpan daftar ini."</p>
        {daftar(isi, |x| &mut x.dokumen, |d| format!("{} · {}", d.kode.to_uppercase(), d.judul), |isi, i, d: Sop| view! {
            {isian("Kode", "text", d.kode, move |v| isi.update(|x| x.dokumen[i].kode = v.trim().to_lowercase()))}
            {isian("Judul", "text", d.judul, move |v| isi.update(|x| x.dokumen[i].judul = v))}
            {isian("Bab", "text", d.bab, move |v| isi.update(|x| x.dokumen[i].bab = v))}
            {pilihan("Status", &Status::SEMUA, Status::label, d.status, move |v| isi.update(|x| x.dokumen[i].status = v))}
        }.into_any(), ("Tambah dokumen", || Sop { kode: String::new(), judul: String::new(), bab: String::new(), status: Status::Usulan }), true)}
    }.into_any()
}

fn form_dokumen(isi: RwSignal<Dokumen>) -> AnyView {
    view! {
        <h2>"Langkah prosedur"</h2>
        {daftar(isi, |x| &mut x.langkah, |l| l.kegiatan.clone(), |isi, i, l: Langkah| view! {
            {area("Kegiatan", &l.kegiatan, move |v| isi.update(|x| x.langkah[i].kegiatan = v.trim().into()))}
            {area("Pelaksana, satu per baris", &l.pelaksana.join("\n"), move |v| isi.update(|x| x.langkah[i].pelaksana = baris_teks(&v)))}
            {isian("Kelengkapan", "text", l.kelengkapan, move |v| isi.update(|x| x.langkah[i].kelengkapan = v))}
            {isian("Waktu", "text", l.waktu, move |v| isi.update(|x| x.langkah[i].waktu = v))}
            {isian("Hasil", "text", l.hasil, move |v| isi.update(|x| x.langkah[i].hasil = v))}
            {pilihan("Titik keputusan", &[false, true], |k| if k { "Ya" } else { "Tidak" }, l.keputusan, move |v| isi.update(|x| x.langkah[i].keputusan = v))}
        }.into_any(), ("Tambah langkah", Langkah::default), true)}
        <h2>"Bagian lain"</h2>
        {daftar(isi, |x| &mut x.bagian, |b| if b.judul.is_empty() { "Tanpa judul".into() } else { b.judul.clone() }, |isi, i, b: Bagian| view! {
            {isian("Judul", "text", b.judul, move |v| isi.update(|x| x.bagian[i].judul = v))}
            {area("Isi, satu butir per baris", &b.isi.join("\n"), move |v| isi.update(|x| x.bagian[i].isi = baris_teks(&v)))}
            {area("Tabel, kolom dipisah tanda |", &b.tabel.iter().map(|r| r.join(" | ")).collect::<Vec<_>>().join("\n"), move |v| isi.update(|x| {
                x.bagian[i].tabel = baris_teks(&v).iter().map(|r| r.split('|').map(|k| k.trim().to_string()).collect()).collect();
            }))}
        }.into_any(), ("Tambah bagian", Bagian::default), true)}
    }.into_any()
}
