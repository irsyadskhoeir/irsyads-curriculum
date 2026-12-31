use super::animasi::{self, Adegan};
use super::{
    akhir, awal, bulan, dalam, ekspor, hari, hijriah, kelas, pada, pdf::Pilihan, pekan,
    rentang_bulan, singkat, HARI,
};
use crate::{
    data::{self, Jenis, Kalender, Kegiatan, Status},
    visual::ikon,
};
use leptos::{html, prelude::*};
use time::Date;
use wasm_bindgen::JsCast;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    Bulan,
    Tahun,
    Daftar,
}

#[derive(Clone, Copy)]
struct Tampilan {
    data: StoredValue<Kalender>,
    kini: Date,
    min: Date,
    max: Date,
    fokus: RwSignal<Date>,
    jenis: RwSignal<Option<Jenis>>,
    mode: RwSignal<Mode>,
    hari: RwSignal<Option<Date>>,
    dialog: NodeRef<html::Dialog>,
    gagal: RwSignal<bool>,
}
impl Tampilan {
    fn buka(self, d: Option<Date>) {
        self.gagal.set(false);
        if self.mode.get_untracked() == Mode::Tahun {
            if let Some(tanggal) = d {
                self.fokus.set(awal(tanggal));
            }
        }
        self.hari.set(d);
        if let Some(dialog) = self.dialog.get_untracked() {
            if !dialog.open() {
                let _ = dialog.show_modal();
            }
            dialog.set_scroll_top(0);
        }
    }
    fn pilihan(self, e: &Kegiatan) -> bool {
        self.jenis.get().is_none_or(|j| j == e.jenis)
    }
    fn tutup(self) {
        if let Some(dialog) = self.dialog.get_untracked() {
            dialog.close();
        }
    }
    fn hasil(self, berhasil: bool) {
        self.gagal.set(!berhasil);
        if berhasil {
            self.tutup();
        }
    }
}

pub(crate) fn halaman(k: Memo<Kalender>) -> impl IntoView {
    let kini = js_sys::Date::new(&(js_sys::Date::now() + 25_200_000.).into())
        .to_iso_string()
        .as_string()
        .and_then(|s| super::tanggal(s.get(..10)?))
        .unwrap_or(Date::MIN);
    move || {
        let k = k.get();
        let daftar = rentang_bulan(&k);
        let Some((&min, &akhir_bulan)) = daftar.first().zip(daftar.last()) else {
            return view! {
                <section class="judul">
                    <h1>"Kalender akademik"</h1>
                    <p>"Jadwal tahun pelajaran ini belum tersedia."</p>
                </section>
            }
            .into_any();
        };
        let t = Tampilan {
            data: StoredValue::new(k),
            kini,
            min,
            max: akhir(akhir_bulan),
            fokus: RwSignal::new(awal(kini).clamp(min, akhir_bulan)),
            jenis: RwSignal::new(None),
            mode: RwSignal::new(Mode::Bulan),
            hari: RwSignal::new(None),
            dialog: NodeRef::new(),
            gagal: RwSignal::new(false),
        };
        isi(t, daftar).into_any()
    }
}

fn isi(t: Tampilan, daftar: Vec<Date>) -> impl IntoView {
    let jeda = animasi::jeda();
    let (tahun, status, versi, sumber) = t
        .data
        .with_value(|k| (k.tahun.clone(), k.status, k.versi.clone(), k.sumber.clone()));
    view! {
        <section class="kal" class:kal-jeda=move || jeda.get()>
            <header class="kal-hero">
                {animasi::langit()}
                <div class="kal-sampul">
                    <span class="label">
                        <span class="pendek"></span>
                        "MA INSAN CENDEKIA NUSANTARA"
                    </span>
                    <h1>"Kalender "<em>"akademik"</em></h1>
                    <div class="kal-khat" lang="ar" dir="rtl">"التقويم الدراسي"</div>
                    <div class="kal-tahun">
                        "Tahun pelajaran "{tahun}<span>{status.label()}</span>
                    </div>
                    <div class="kal-pita">
                        <button class="btn" on:click=move |_| t.buka(None)>
                            {ikon("download")}"Unduh kalender"
                        </button>
                        {animasi::kontrol(jeda)}
                    </div>
                </div>
            </header>
            {alat(t)}
            {move || {
                if t.mode.get() == Mode::Daftar {
                    daftar_agenda(t, daftar.clone()).into_any()
                } else if t.mode.get() == Mode::Tahun {
                    tahunan(t, &daftar).into_any()
                } else {
                    let opsi = daftar.clone();
                    view! {
                        <div class="kal-layout">
                            <div class="kal-panel kal-utama">
                                {navigasi(t, opsi)}
                                {move || periode_hijriah(t.fokus.get())}
                                <div class="kal-pekan" aria-hidden="true">
                                    {HARI.map(|n| view! { <span>{&n[..3]}</span> })}
                                </div> <div class="kal-kisi">{move || kisi(t, t.fokus.get())}</div>
                            </div>
                            {samping(t)}
                        </div>
                    }
                        .into_any()
                }
            }}
            {panduan()}
            <div class="kal-sumber">
                <span>{sumber}" · Versi "{versi}</span>
                {(status == Status::Usulan)
                    .then_some("Tunggu surat resmi madrasah sebelum mengatur perjalanan.")}
            </div>
            <dialog
                node_ref=t.dialog
                class="kal-modal"
                aria-labelledby="kal-judul"
                on:click=move |ev| {
                    if ev
                        .target()
                        .is_some_and(|el| el.is_instance_of::<web_sys::HtmlDialogElement>())
                    {
                        t.tutup();
                    }
                }
            >
                <div>
                    <button class="kal-close" aria-label="Tutup" on:click=move |_| t.tutup()>
                        {ikon("close")}
                    </button>
                    {move || match t.hari.get() {
                        Some(d) => detail(t, d).into_any(),
                        None => pilihan_unduh(t).into_any(),
                    }}
                    <p hidden=move || !t.gagal.get() role="alert">
                        "Unduhan gagal. Silakan coba lagi."
                    </p>
                </div>
            </dialog>
        </section>
    }
}

fn periode_hijriah(b: Date) -> impl IntoView {
    hijriah::periode(b).map(|(latin, arab)| view! {
        <div class="kal-hilal">
            <span>
                <svg width="16" height="16" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true">
                    <path d="M14 2A10 10 0 1 0 22 15 9 9 0 0 1 14 2M18 3l1 3 3 1-3 1-1 3-1-3-3-1 3-1Z"/>
                </svg>
                {latin}
            </span>
            <span lang="ar" dir="rtl">{arab}</span>
        </div>
    })
}

fn panduan() -> impl IntoView {
    view! {
        <section class="kal-panel kal-pandu" aria-label="Panduan kalender">
            <div>
                <h3>"Panduan kalender"</h3>
                <p>"Pilih tanggal untuk melihat semua agenda hari itu. Warna menandai jenis agenda. Tanggal 02–04 mencakup tanggal 2, 3, dan 4."</p>
                <div class="kal-kunci">{Jenis::SEMUA.map(|j| view! {
                    <span class=kelas(j)>{j.label()}</span>
                })}</div>
            </div>
            <div>
                <h3>"Singkatan"</h3>
                <dl>
                    <dt>"ASAS"</dt><dd>"Asesmen Sumatif Akhir Semester"</dd>
                    <dt>"STS"</dt><dd>"Sumatif Tengah Semester"</dd>
                    <dt>"SP"</dt><dd>"Semester Pendek"</dd>
                    <dt>"KTI"</dt><dd>"Karya Tulis Ilmiah"</dd>
                </dl>
            </div>
            <div>
                <h3>"Menyimpan jadwal"</h3>
                <p>"Pilih PDF A3 untuk poster atau A4 untuk dicetak di rumah. Gunakan berkas .ics untuk kalender ponsel. Unduh ulang jika jadwal berubah. Semua waktu dalam WIB."</p>
            </div>
            <p class="kal-acuan"><strong>"Kalender Hijriah. "</strong>
                "Angka kecil menunjukkan tanggal Hijriah menurut Ummulqura. Awal bulan dan hari raya di Indonesia mengikuti penetapan pemerintah. Agenda madrasah tetap mengikuti tanggal Masehi yang tercantum."
            </p>
        </section>
    }
}

fn tahunan(t: Tampilan, daftar: &[Date]) -> impl IntoView {
    let bulan_aktif = daftar.iter().copied().map(|b| {
        let tampilkan = move |_| {
            t.fokus.set(b);
            t.mode.set(Mode::Bulan);
            request_animation_frame(move || {
                if let Ok(Some(el)) = document().query_selector(".kal-pilih select") {
                    if let Some(pilih) = el.dyn_ref::<web_sys::HtmlElement>() {
                        let _ = pilih.focus();
                        pilih.scroll_into_view_with_bool(true);
                    }
                }
            });
        };
        view! {
            <article class="kal-panel kal-mini">
                <h2>
                    <button on:click=tampilkan aria-label=format!("Buka bulan {}",bulan(b))>
                        {bulan(b)}{ikon("next")}
                    </button>
                </h2>
                <div class="kal-pekan" aria-hidden="true">
                    {HARI.map(|n| view! { <span>{&n[..3]}</span> })}
                </div>
                <div class="kal-kisi">{move || kisi(t,b)}</div>
                {move || t.data.with_value(|k| {
                    let acara = k.kegiatan.iter().filter(|e| t.pilihan(e) && dalam(e,b)).collect::<Vec<_>>();
                    let n = acara.len();
                    view! {
                        <details>
                            <summary>{format!("{n} agenda")}{ikon("down")}</summary>
                            {acara.into_iter().map(|e| {
                                let d = tanggal_awal(e,b);
                                view! {
                                    <button class=kelas(e.jenis) on:click=move |_| t.buka(Some(d))>
                                        <b>{singkat(e,b)}</b>{e.judul.clone()}
                                    </button>
                                }
                            }).collect_view()}
                            {(n==0).then_some("Tidak ada agenda untuk pilihan ini.")}
                        </details>
                    }
                })}
            </article>
        }
    }).collect_view();
    view! { <div class="kal-tahunan">{bulan_aktif}</div> }
}

fn navigasi(t: Tampilan, daftar: Vec<Date>) -> impl IntoView {
    let f = t.fokus;
    let ganti = move |ev| {
        if let Some(d) = super::tanggal(&event_target_value(&ev)) {
            f.set(d);
        }
    };
    view! {
        <div class="kal-nav">
            <div class="kal-pilih">
                <h2 aria-live="polite">{move || bulan(f.get())}</h2>
                {ikon("down")}
                <select aria-label="Pilih bulan" on:change=ganti>
                    {daftar
                        .into_iter()
                        .map(|d| {
                            view! {
                                <option value=d.to_string() prop:selected=move || d == f.get()>
                                    {bulan(d)}
                                </option>
                            }
                        })
                        .collect_view()}
                </select>
            </div>
            {(t.min..=t.max)
                .contains(&t.kini)
                .then(|| {
                    view! {
                        <button
                            class="kal-kini"
                            on:click=move |_| {
                                f.set(awal(t.kini));
                                t.buka(Some(t.kini));
                            }
                        >
                            "Hari ini"
                        </button>
                    }
                })}
            <button
                aria-label="Bulan sebelumnya"
                disabled=move || { f.get() <= t.min }
                on:click=move |_| {
                    if let Some(d) = f.get().previous_day() {
                        f.set(awal(d));
                    }
                }
            >
                {ikon("prev")}
            </button>
            <button
                aria-label="Bulan berikutnya"
                disabled=move || { akhir(f.get()) >= t.max }
                on:click=move |_| {
                    if let Some(d) = akhir(f.get()).next_day() {
                        f.set(d);
                    }
                }
            >
                {ikon("next")}
            </button>
        </div>
    }
}

fn navigasi_tanggal(t: Tampilan, d: Date, ev: &web_sys::KeyboardEvent) {
    if ev.alt_key() || ev.ctrl_key() || ev.meta_key() {
        return;
    }
    let n = match ev.key().as_str() {
        "ArrowRight" => 1,
        "ArrowLeft" => -1,
        "ArrowDown" => 7,
        "ArrowUp" => -7,
        _ => return,
    };
    ev.prevent_default();
    if let Some(baru) = d
        .checked_add(time::Duration::days(n))
        .filter(|b| (t.min..=t.max).contains(b))
    {
        if awal(baru) != awal(d) {
            t.fokus.set(awal(baru));
        }
        request_animation_frame(move || {
            if let Some(el) = document()
                .get_element_by_id(&format!("hari-{baru}"))
                .and_then(|e| e.dyn_into::<web_sys::HtmlElement>().ok())
            {
                let _ = el.focus();
            }
        });
    }
}

fn kisi(t: Tampilan, b: Date) -> impl IntoView {
    t.data.with_value(|k| {
        pekan(b)
            .map(|d| {
                let Some(d) = d else {
                    return view! { <span class="kal-blank"></span> }.into_any();
                };
                let iso = d.to_string();
                let acara = k
                    .kegiatan
                    .iter()
                    .filter(|e| t.pilihan(e) && pada(e, &iso))
                    .collect::<Vec<_>>();
                let nama = acara
                    .iter()
                    .map(|e| e.judul.as_str())
                    .collect::<Vec<_>>()
                    .join(", ");
                let hijri = hijriah::tanggal(d);
                let mut label = format!(
                    "{}, {}. {} agenda. {nama}",
                    hari(d),
                    data::rentang(&iso, &iso),
                    acara.len()
                );
                if let Some(h) = hijri {
                    label.push_str(". ");
                    label.push_str(&hijriah::latin(h));
                }
                let ekstra = acara.len().saturating_sub(2);
                view! {
            <button
                class="kal-day"
                id=format!("hari-{iso}")
                on:keydown=move |ev| navigasi_tanggal(t, d, &ev)
                aria-label=label
                aria-haspopup="dialog"
                aria-current=(d == t.kini).then_some("date")
                on:click=move |_| t.buka(Some(d))
            >
                <span class="kal-num">{d.day()}</span>
                {hijri.map(|h| view! {
                    <small class="kal-hari-h" title=hijriah::latin(h) aria-hidden="true">{h.day()}</small>
                })}
                <span class="kal-mark">
                    {acara
                        .into_iter()
                        .take(2)
                        .map(|e| view! { <span class=kelas(e.jenis)>{e.judul.clone()}</span> })
                        .collect_view()}
                    {(ekstra > 0).then(|| view! { <b>{format!("+{ekstra}")}</b> })}
                </span>
            </button>
        }.into_any()
            })
            .collect_view()
    })
}

fn samping(t: Tampilan) -> impl IntoView {
    view! {
        <aside class="kal-panel kal-agenda">
            {move || {
                let b = t.fokus.get();
                t.data
                    .with_value(|k| {
                        let item = k
                            .kegiatan
                            .iter()
                            .filter(|e| t.pilihan(e) && dalam(e, b))
                            .collect::<Vec<_>>();
                        let n = item.len();
                        view! {
                            <div class="kal-sub">
                                <h3>"Agenda bulan ini"</h3>
                                <b>{n}</b>
                            </div>
                            <div
                                class="kal-isi"
                                tabindex="0"
                                role="region"
                                aria-label=format!("Agenda {}", bulan(b))
                            >
                                {(n == 0).then_some("Tidak ada agenda untuk pilihan ini.")}
                                {item
                                    .into_iter()
                                    .map(|e| {
                                        let d = tanggal_awal(e, b);
                                        view! {
                                            <button
                                                class=kelas(e.jenis)
                                                on:click=move |_| t.buka(Some(d))
                                            >
                                                <span class="kal-range">{singkat(e, b)}</span>
                                                <span>
                                                    <strong>{e.judul.clone()}</strong>
                                                    <small>{e.jenis.label()}</small>
                                                </span>
                                                {ikon("next")}
                                            </button>
                                        }
                                    })
                                    .collect_view()}
                            </div>
                        }
                    })
            }}
        </aside>
    }
}
fn tanggal_awal(e: &Kegiatan, b: Date) -> Date {
    super::tanggal(&e.mulai).unwrap_or(b).max(b)
}
fn daftar_agenda(t: Tampilan, daftar: Vec<Date>) -> impl IntoView {
    let lama = RwSignal::new(false);
    let fg = RwSignal::new(None::<Date>);
    view! {
        <div class="kal-panel kal-list">
            <div class="kal-control">
                <select
                    aria-label="Bulan agenda"
                    on:change=move |ev| fg.set(super::tanggal(&event_target_value(&ev)))
                >
                    <option value="">"Semua bulan"</option>
                    {daftar
                        .into_iter()
                        .map(|d| view! { <option value=d.to_string()>{bulan(d)}</option> })
                        .collect_view()}
                </select>
                <label>
                    <input
                        type="checkbox"
                        on:change=move |ev| lama.set(event_target_checked(&ev))
                    />
                    "Tampilkan yang sudah lewat"
                </label>
            </div>
            {move || {
                t
                    .data
                    .with_value(|k| {
                        let bulan = fg.get();
                        let mut n = 0;
                        let baris = k
                            .kegiatan
                            .iter()
                            .filter(|e| {
                                t.pilihan(e)
                                    && (lama.get() || super::tanggal(&e.selesai) >= Some(t.kini))
                                    && bulan.is_none_or(|b| dalam(e, b))
                            })
                            .map(|e| {
                                n += 1;
                                let d = tanggal_awal(e, bulan.unwrap_or(t.min));
                                view! {
                                    <button class=kelas(e.jenis) on:click=move |_| t.buka(Some(d))>
                                        <b>{data::rentang(&e.mulai, &e.selesai)}</b>
                                        <span>
                                            <strong>{e.judul.clone()}</strong>
                                            <small>{e.jenis.label()}" · "{e.kepastian.label()}</small>
                                            {e.catatan.clone()}
                                        </span>
                                        {ikon("next")}
                                    </button>
                                }
                            })
                            .collect_view();
                        view! {
                            {baris}
                            {(n == 0)
                                .then(|| view! { <p>"Tidak ada agenda untuk pilihan ini."</p> })}
                        }
                    })
            }}
        </div>
    }
}
fn detail(t: Tampilan, d: Date) -> impl IntoView {
    let iso = d.to_string();
    let pindah = move |pilih: Option<Date>| {
        if let Some(h) = pilih {
            t.fokus.set(awal(h));
            t.buka(Some(h));
        }
    };
    t.data.with_value(|k| {
        let agenda = k
            .kegiatan
            .iter()
            .filter(|e| pada(e, &iso))
            .collect::<Vec<_>>();
        let kosong = agenda.is_empty();
        let adegan = Adegan::pilih(&agenda);
        view! {
            {adegan.efek()}
            <header class="kal-seni" data-adegan=adegan.kelas()>
                {adegan.gambar()}
                <span class="label">{hari(d)}" · "{k.status.label()}</span>
                <h2 id="kal-judul" aria-live="polite">
                    {data::rentang(&iso, &iso)}
                </h2>
            </header>
            {hijriah::tanggal(d).map(|h| view! {
                <div class="kal-hilal kal-hari-lengkap">
                    <span>{hijriah::latin(h)}</span>
                    <span lang="ar" dir="rtl">{hijriah::arab(h)}</span>
                </div>
            })}
            <div class="kal-detail">
                {kosong
                    .then(|| view! { <p>"Belum ada agenda yang tercatat pada tanggal ini."</p> })}
                {agenda
                    .into_iter()
                    .map(|e| {
                        let salinan = e.clone();
                        view! {
                            <article class=kelas(e.jenis)>
                                <div>
                                    <b>{e.jenis.label()}</b>
                                    <span>{e.kepastian.label()}</span>
                                </div>
                                <h3>{e.judul.clone()}</h3>
                                {(e.selesai != e.mulai)
                                    .then(|| {
                                        view! {
                                            <small>{data::rentang(&e.mulai, &e.selesai)}</small>
                                        }
                                    })}
                                <p>{e.catatan.clone()}</p>
                                <button on:click=move |_| {
                                    let hasil = t.data.with_value(|k| ekspor::simpan(k, Some(&salinan)));
                                    t.hasil(hasil.is_ok());
                                }>{ikon("calendar")}"Simpan ke kalender (.ics)"</button>
                            </article>
                        }
                    })
                    .collect_view()}
            </div>
            <div class="kal-actions">
                <button disabled=d == t.min on:click=move |_| pindah(d.previous_day())>
                    {ikon("prev")}
                    "Sebelumnya"
                </button>
                <button disabled=d == t.max on:click=move |_| pindah(d.next_day())>
                    "Berikutnya"
                    {ikon("next")}
                </button>
            </div>
        }
    })
}

fn pilihan_unduh(t: Tampilan) -> impl IntoView {
    let b = t.fokus.get();
    let (a3, a4) = t.data.with_value(super::pdf::jumlah_halaman);
    let pilihan = move |mode: Option<Pilihan>, nama: String, info: &'static str| {
        view! {
            <button
                class="kal-unduh"
                on:click=move |_| {
                    let hasil = t.data.with_value(|k| match mode {
                        None => ekspor::simpan(k, None),
                        Some(m) => ekspor::cetak(k, m),
                    });
                    t.hasil(hasil.is_ok());
                }
            >
                <span>{if mode.is_some() { "PDF" } else { "ICS" }}</span>
                <span>
                    <strong>{nama}</strong>
                    <small>{info}</small>
                </span>
                {ikon("download")}
            </button>
        }
    };
    view! {
        <header class="kal-salin">
            <span class="label">
                {t.data.with_value(|k| format!("{} · {}", k.tahun, k.status.label()))}
            </span>
            <h2 id="kal-judul">"Unduh kalender"</h2>
        </header>
        <div class="kal-files">
            {pilihan(
                Some(Pilihan::Poster),
                "Poster merah · A3".into(),
                if a3 == 1 { "1 halaman · Keterangan di bawah setiap bulan" } else { "Poster dengan keterangan tiap bulan" },
            )}
            {pilihan(
                Some(Pilihan::Klasik),
                "Poster klasik · A3".into(),
                "Mendatar · Latar putih dengan penanda warna",
            )}
            {pilihan(
                Some(Pilihan::Tahunan),
                "Kalender tahunan · A4".into(),
                if a4 == 2 { "2 halaman · Keterangan di bawah setiap bulan" } else { "Keterangan di bawah setiap bulan" },
            )}
            {pilihan(Some(Pilihan::Bulan(b)), format!("{} · A4",bulan(b)), "Masehi dan Hijriah · Agenda di bawah tanggal")}
            {pilihan(Some(Pilihan::Seri), "Seri bulanan · A4".into(), "Semua bulan dalam satu PDF bergambar")}
            {pilihan(
                Some(Pilihan::Lengkap),
                "Kalender lengkap".into(),
                "A4 · Kalender tahunan dan rincian tiap bulan",
            )} {pilihan(None, "Kalender digital".into(), "Impor ke Google, Apple, atau Outlook")}
            <p>"Semua jenis agenda disertakan. Unduh kembali jika ada pembaruan jadwal."</p>
        </div>
    }
}

fn alat(t: Tampilan) -> impl IntoView {
    let tombol = move |v: Mode, i, n| {
        view! {
            <button
                aria-pressed=move || (t.mode.get() == v).to_string()
                on:click=move |_| t.mode.set(v)
            >
                {ikon(i)}
                {n}
            </button>
        }
    };
    let filter = move |j: Option<Jenis>| {
        view! {
            <button
                class=j.map_or("semua", kelas)
                aria-pressed=move || (t.jenis.get() == j).to_string()
                on:click=move |_| t.jenis.set(j)
            >
                {j.map(|_| view! { <i aria-hidden="true"></i> })}
                {j.map_or("Semua", Jenis::label)}
            </button>
        }
    };
    view! {
        <div class="kal-tools">
            <div role="group" aria-label="Tampilan kalender" class="kal-mode">
                {tombol(Mode::Bulan, "calendar", "Bulan")}
                {tombol(Mode::Tahun, "grid", "Tahun")}
                {tombol(Mode::Daftar, "list", "Daftar")}
            </div>
            <div role="group" aria-label="Jenis agenda" class="kal-filter">
                {filter(None)}
                {Jenis::SEMUA.map(|j| filter(Some(j)))}
            </div>
        </div>
    }
}
