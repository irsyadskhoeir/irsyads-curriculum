//! Tema terang dan gelap: ikuti perangkat sampai pengunjung memilih sendiri.
use leptos::prelude::*;

const KUNCI: &str = "curriculum:tema";

fn simpanan() -> Option<web_sys::Storage> {
    window().local_storage().ok().flatten()
}

fn awal() -> bool {
    match simpanan()
        .and_then(|s| s.get_item(KUNCI).ok().flatten())
        .as_deref()
    {
        Some("gelap") => true,
        Some("terang") => false,
        _ => window()
            .match_media("(prefers-color-scheme: dark)")
            .ok()
            .flatten()
            .is_some_and(|m| m.matches()),
    }
}

fn pasang(gelap: bool) {
    if let Some(akar) = document().document_element() {
        let _ = akar.set_attribute("data-theme", if gelap { "dark" } else { "light" });
    }
}

#[component]
pub(crate) fn Tombol() -> impl IntoView {
    let gelap = RwSignal::new(awal());
    pasang(gelap.get_untracked());
    view! {
        <button
            type="button"
            class="tema"
            aria-pressed=move || gelap.get().to_string()
            on:click=move |_| {
                let baru = !gelap.get_untracked();
                gelap.set(baru);
                pasang(baru);
                if let Some(s) = simpanan() {
                    let _ = s.set_item(KUNCI, if baru { "gelap" } else { "terang" });
                }
            }
            aria-label="Ubah tema"
            title="Ubah tema"
        >
            {move || crate::visual::ikon(if gelap.get() { "sun" } else { "moon" })}
        </button>
    }
}

pub fn pilihan(kunci: &str) -> RwSignal<String> {
    let id = expect_context::<crate::api::Sinyal>()
        .with_untracked(|s| s["user"]["id"].as_i64().unwrap_or_default());
    let nama = format!("kurikulum:{id}:{kunci}");
    let nilai = RwSignal::new(
        simpanan()
            .and_then(|s| s.get_item(&nama).ok().flatten())
            .unwrap_or_default(),
    );
    Effect::new(move || {
        let baru = nilai.get();
        if let Some(s) = simpanan() {
            let _ = s.set_item(&nama, &baru);
        }
    });
    nilai
}
