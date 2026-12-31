use crate::{
    api::{self, baris, param, teks},
    visual::ikon,
};
use leptos::{ev, prelude::*};
use serde_json::Value;
use std::time::Duration;

fn link(to: &str) -> String {
    match to.split_once('/') {
        Some(("sop", "47")) => "/kurikulum/sop/r36a-47/".into(),
        Some(("sop", angka)) if angka.parse::<u8>().is_ok() => format!(
            "/kurikulum/sop/sop-kur-{:02}/",
            angka.parse::<u8>().unwrap_or_default()
        ),
        Some(("sop", q)) => format!("/kurikulum/sop/?q={q}"),
        Some(("pustaka", _)) => "/kurikulum/pustaka/".into(),
        Some((k, _)) => format!("/kurikulum/tim/?b={k}"),
        _ => "/kurikulum/tim/?b=raker".into(),
    }
}
fn pantau(board: api::Sinyal) {
    if let Ok(i) = set_interval_with_handle(
        move || {
            if !document().hidden() {
                let rev = board.with_untracked(|v| v["revision"].as_i64().unwrap_or_default());
                leptos::task::spawn_local(async move {
                    if let Ok(v) = api::kirim(&format!("api/board?since={rev}"), None, "").await {
                        if v["unchanged"] != true {
                            board.try_set(v);
                        }
                    }
                });
            }
        },
        Duration::from_secs(10),
    ) {
        on_cleanup(move || i.clear());
    }
}
#[expect(
    clippy::too_many_lines,
    reason = "Kontrol layar penuh dan navigasi berbagi keadaan komponen Leptos ini"
)]
pub fn ruang() -> AnyView {
    let sumber = api::ambil("api/media/paparan.json");
    let board = api::ambil("api/board");
    pantau(board);
    let pos = RwSignal::new(
        param("bagian")
            .parse::<usize>()
            .unwrap_or(1)
            .saturating_sub(1)
            .min(12),
    );
    let catatan = RwSignal::new(false);
    let animasi = crate::tema::pilihan("animasi");
    let gerak = RwSignal::new(animasi.get_untracked() != "mati");
    Effect::new(move || {
        animasi.set(if gerak.get() {
            "aktif".into()
        } else {
            "mati".into()
        });
    });
    let pindah = move |maju: bool| {
        let n = sumber
            .with_untracked(|v| v.as_array().map_or(0, Vec::len))
            .saturating_sub(1);
        pos.update(|p| {
            *p = if maju {
                (*p + 1).min(n)
            } else {
                p.saturating_sub(1)
            }
        });
    };
    let penuh = move || {
        if document().fullscreen_element().is_some() {
            document().exit_fullscreen();
        } else if let Some(el) = document().document_element() {
            let _ = el.request_fullscreen();
        }
    };
    let keys = window_event_listener(ev::keydown, move |e| {
        if e.alt_key()
            || e.ctrl_key()
            || e.meta_key()
            || document()
                .active_element()
                .is_some_and(|e| e.tag_name() == "SELECT")
        {
            return;
        }
        match e.key().as_str() {
            "ArrowRight" | "PageDown" => {
                e.prevent_default();
                pindah(true);
            }
            "ArrowLeft" | "PageUp" => {
                e.prevent_default();
                pindah(false);
            }
            "f" | "F" => penuh(),
            "n" | "N" => catatan.update(|v| *v = !*v),
            "Escape" => catatan.set(false),
            _ => (),
        }
    });
    on_cleanup(move || keys.remove());
    let aktif = move || sumber.with(|d| d[pos.get()].clone());
    view! {
        <div class="kontrol">
            <a href="/kurikulum/tim/?b=raker">{ikon("left")}"Raker"</a>
            <select
                aria-label="Bagian presentasi"
                on:change=move |e| pos.set(event_target_value(&e).parse().unwrap_or_default())
            >
                {move || {
                    baris(&sumber.get())
                        .into_iter()
                        .enumerate()
                        .map(|(i, v)| {
                            view! {
                                <option value=i.to_string() selected=i == pos.get()>
                                    {format!("{:02} · {}", i + 1, teks(&v["part"]))}
                                </option>
                            }
                        })
                        .collect_view()
                }}
            </select>
            <button on:click=move |_| gerak.update(|v| *v = !*v) aria-pressed=move || gerak.get().to_string()>
                "Animasi"
            </button>
            <button
                on:click=move |_| catatan.update(|v| *v = !*v)
                aria-pressed=move || catatan.get().to_string()
            >
                "Catatan"
            </button>
            <button aria-label="Layar penuh" title="Layar penuh (F)" on:click=move |_| penuh()>
                {ikon("up")}
            </button>
        </div>
        <div class="layar" class:diam=move || !gerak.get()>
            {move || {
                let data = aktif();
                if data.is_null() {
                    return view! {
                        <p>
                            {sumber.with(|v| v["error"].as_str().unwrap_or("Memuat paparan…").to_string())}
                        </p>
                    }
                        .into_any();
                }
                slide(&data, board)
            }}
        </div>
        <aside class="catatan" hidden=move || !catatan.get()>
            <button aria-label="Tutup catatan" on:click=move |_| catatan.set(false)>
                {ikon("close")}
            </button>
            <h3>"Catatan penyaji"</h3>
            <p>{move || teks(&aktif()["note"])}</p>
            <a target="_blank" rel="noopener" href="/kurikulum/tim/?b=raker">
                "Buka catatan rapat ↗"
            </a>
            <a target="_blank" rel="noopener" href="/kurikulum/pustaka/">
                "Pustaka ↗"
            </a>
            <a target="_blank" rel="noopener" href="/kurikulum/api/media/paparan.pdf">
                "PDF presentasi ↗"
            </a>
            {move || {
                let u = sumber.with(|s| teks(&s[0]["ppt"]));
                u.starts_with("https://")
                    .then(|| {
                        view! {
                            <a target="_blank" rel="noreferrer" href=u>
                                "PowerPoint ↗"
                            </a>
                        }
                    })
            }}
        </aside>
        <div class="kontrol bawah">
            <a target="_blank" rel="noopener" href=move || link(&teks(&aktif()["to"]))>
                {move || {
                    if aktif()["kind"] == "option" {
                        "Hasil raker".to_owned()
                    } else {
                        teks(&aktif()["label"])
                    }
                }}
                {ikon("up")}
            </a>
            <button aria-label="Sebelumnya" disabled=move || pos.get() == 0 on:click=move |_| pindah(false)>
                {ikon("left")}
            </button>
            <b>{move || format!("{:02} / {:02}", pos.get() + 1, baris(&sumber.get()).len())}</b>
            <button
                aria-label="Berikutnya"
                disabled=move || { pos.get() + 1 >= sumber.with(|d| d.as_array().map_or(0, Vec::len)) }
                on:click=move |_| pindah(true)
            >
                {ikon("right")}
            </button>
        </div>
    }.into_any()
}

#[expect(
    clippy::too_many_lines,
    reason = "Satu templat Leptos dengan setiap elemen dan atribut pada baris terpisah"
)]
fn slide(v: &Value, board: api::Sinyal) -> AnyView {
    let jenis = teks(&v["kind"]);
    let opsi = jenis == "option";
    let pilihan = crate::tema::pilihan("asas");
    let grafik = baris(&v["grafik"]);
    let max = grafik
        .iter()
        .filter_map(|r| r[1].as_i64())
        .max()
        .unwrap_or(1)
        .max(1);
    let satuan = if jenis == "clinic" { "guru" } else { "murid" };
    view! {
        <article class="slide" class:pembuka=jenis == "intro">
            <small>{teks(&v["part"])}</small>
            <h1>{teks(&v["title"])}</h1>
            <p>{teks(&v["lead"])}</p>
            <div class="pokok">
                {baris(&v["rows"])
                    .into_iter()
                    .enumerate()
                    .map(|(i, r)| {
                        let id = teks(&r[0]);
                        let kode = StoredValue::new(id.clone());
                        view! {
                            <section style=format!("animation-delay:{}ms", i * 130 + 120)>
                                <strong>{id}</strong>
                                <h3>{teks(&r[1])}</h3>
                                <p>{teks(&r[2])}</p>
                                {opsi
                                    .then(|| {
                                        view! {
                                            <button
                                                aria-pressed=move || {
                                                    (pilihan.get() == kode.get_value()).to_string()
                                                }
                                                on:click=move |_| pilihan.set(kode.get_value())
                                            >
                                                "Pilih usulan"
                                            </button>
                                        }
                                    })}
                            </section>
                        }
                    })
                    .collect_view()}
            </div>
            {grafik
                .into_iter()
                .enumerate()
                .map(|(i, r)| {
                    let n = r[1].as_i64().unwrap_or_default();
                    view! {
                        <div class="graf">
                            <b>{teks(&r[0])}</b>
                            <span>
                                <i style=format!("width:{}%;animation-delay:{}ms", 100 * n / max, i * 80) />
                            </span>
                            <b>{format!("{n} {satuan}")}</b>
                        </div>
                    }
                })
                .collect_view()}
            {opsi
                .then(|| {
                    view! {
                        <small>
                            {move || {
                                format!("Preferensi Anda · {} · Konfirmasikan di forum", pilihan.get())
                            }}
                        </small>
                    }
                })}
            {(jenis == "end")
                .then(|| {
                    view! {
                        <div class="agendaakhir">
                            {move || {
                                baris(&board.get()["entries"])
                                    .into_iter()
                                    .filter(|e| e["kind"] == "raker")
                                    .map(|e| {
                                        view! {
                                            <a
                                                target="_blank"
                                                rel="noopener"
                                                href=format!("/kurikulum/tim/?b=raker&id={}", e["id"])
                                            >
                                                {teks(&e["code"])}
                                                " · "
                                                {teks(&e["data"]["title"])}
                                                <small>{teks(&e["stage"])}</small>
                                            </a>
                                        }
                                    })
                                    .collect_view()
                            }}
                        </div>
                    }
                })}
            <h3 class="tanya">{teks(&v["ask"])}</h3>
            <div class="sumber">{teks(&v["source"])}</div>
        </article>
    }.into_any()
}
