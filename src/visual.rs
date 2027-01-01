use leptos::prelude::*;
pub fn ikon(nama: &str) -> impl IntoView {
    let d=match nama{
 "brand"=>"M12 2 3 6v12l9 4 9-4V6l-9-4Zm0 20V11M3 6l9 5 9-5M7 4l9 5v6l-4 2-4-2V9",
 "user"=>"M16 8a4 4 0 1 1-8 0 4 4 0 0 1 8 0ZM4 21v-2c0-6 16-6 16 0v2",
 "moon"=>"M20 15A9 9 0 0 1 9 3a9.2 9.2 0 1 0 11 12Z",
 "sun"=>"M17 12a5 5 0 1 0-10 0 5 5 0 1 0 10 0ZM12 1v2m0 18v2M1 12h2m18 0h2M4 4l2 2m12 12 2 2M4 20l2-2M18 6l2-2",
 "menu"=>"M3 5h18M3 12h18M3 19h18",
 "close"=>"M5 5l14 14m0-14L5 19",
 "calendar"=>"M3 5h18v16H3ZM7 3v4m10-4v4M3 10h18M7 14h1m4 0h1m4 0h.2M7 17h1m4 0h1",
 "search"=>"M17 10a7 7 0 1 1-14 0 7 7 0 1 1 14 0Zm-2 5 6 6",
 "book"=>"M12 6Q8 3 2 5v14q6-2 10 1 4-3 10-1V5q-6-2-10 1Zm0 0v14M5 9l4 .5M5 13l4 .5M15 9.5l4-.5",
 "sop"=>"M14 4H5v17h14V9m-5-5 5 5h-5V4M8 10h3m-3 5 2 2 5-5",
 "meet"=>"M2 4h20M4 4v13h16V4M12 17v3l-4 2m4-2 4 2M7 13l4-4 3 2 3-3",
 "right"=>"M4 12h16m-7-7 7 7-7 7",
 "left"=>"M20 12H4m7-7-7 7 7 7",
 "lock"=>"M5 10h14v11H5Zm3 0V7a4 4 0 1 1 8 0v3m-4 4v3",
 "grid"=>"M3 3h7v7H3ZM14 3h7v7h-7ZM14 14h7v7h-7ZM3 14h7v7H3Z",
 "list"=>"M3 5h1m4 0h13M3 12h1m4 0h13M3 19h1m4 0h13",
 "down"=>"m6 9 6 6 6-6",
 "prev"=>"m15 6-6 6 6 6",
 "next"=>"m9 6 6 6-6 6",
 "download"=>"M12 3v12m-5-5 5 5 5-5M4 16v5h16v-5",
 _=>"M5 19 19 5M5 5h14v14",
 };
    view! {
        <svg
            aria-hidden="true"
            width="22"
            height="22"
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            stroke-width="1.8"
            stroke-linecap="round"
            stroke-linejoin="round"
        >
            <path d=d />
        </svg>
    }
}
pub fn kepala(kecil: &str, judul: &str, isi: &str) -> impl IntoView {
    view! {
        <div class="judul">
            <span class="label">{kecil.to_owned()}</span>
            <h1>{judul.to_owned()}</h1>
            <p>{isi.to_owned()}</p>
        </div>
    }
}
/// Tombol jeda untuk gerak yang terus berjalan di sebuah panel. Induknya memakai kelas `jeda`.
pub fn jeda(diam: RwSignal<bool>) -> impl IntoView {
    view! {
        <button
            class="putar"
            type="button"
            aria-pressed=move || diam.get().to_string()
            aria-label="Jeda animasi"
            title=move || if diam.get() { "Lanjutkan animasi" } else { "Jeda animasi" }
            on:click=move |_| diam.update(|x| *x = !*x)
        >
            <svg viewBox="0 0 24 24" aria-hidden="true">
                <path d=move || {
                    if diam.get() { "M6 4L20 12L6 20Z" } else { "M5 4H10V20H5ZM14 4H19V20H14Z" }
                } />
            </svg>
        </button>
    }
}
