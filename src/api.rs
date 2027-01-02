use gloo_net::http::Request;
use leptos::ev;
use leptos::{prelude::*, task::spawn_local};
use serde_json::{json, Value};
use wasm_bindgen::JsCast;
pub type Sinyal = RwSignal<Value>;
pub fn param(n: &str) -> String {
    web_sys::UrlSearchParams::new_with_str(&window().location().search().unwrap_or_default())
        .ok()
        .and_then(|v| v.get(n))
        .unwrap_or_default()
}
pub fn teks(v: &Value) -> String {
    v.as_str().unwrap_or_default().to_owned()
}
pub fn baris(v: &Value) -> Vec<Value> {
    v.as_array().cloned().unwrap_or_default()
}
pub fn alih(to: &str) {
    let _ = window().location().set_href(to);
}
pub fn formulir(ev: &ev::SubmitEvent) -> web_sys::FormData {
    ev.prevent_default();
    let f = ev
        .current_target()
        .unwrap()
        .unchecked_into::<web_sys::HtmlFormElement>();
    web_sys::FormData::new_with_form(&f).unwrap()
}
pub fn isi(f: &web_sys::FormData, k: &str) -> String {
    f.get(k).as_string().unwrap_or_default()
}
pub async fn kirim(path: &str, body: Option<Value>, token: &str) -> Result<Value, String> {
    let url = format!("{}/{path}", crate::DASAR);
    let offline = "Layanan tim belum terhubung. Periksa koneksi atau hubungi administrator.";
    let r = if let Some(b) = body {
        Request::post(&url)
            .header("X-Ruang", "kurikulum-v1")
            .header("X-CSRF-Token", token)
            .json(&b)
            .map_err(|_| "Periksa data formulir.")?
            .send()
            .await
    } else {
        Request::get(&url).send().await
    }
    .map_err(|_| offline)?;
    if r.status() == 401 && path != "api/login" && path != "api/session" {
        let _ = window().location().reload();
        return Err("Sesi berakhir.".into());
    }
    if r.status() == 404 {
        return Err("Layanan atau bahan internal belum terpasang di server ini.".into());
    }
    let v = r.json::<Value>().await.map_err(|_| offline)?;
    if !r.ok() {
        return Err(v["error"]
            .as_str()
            .unwrap_or("Permintaan gagal. Periksa isian.")
            .to_owned());
    }
    if matches!(path, "api/logout" | "api/login" | "api/password") {
        crate::guru::perubahan_sesi();
    }
    Ok(v)
}
pub fn ambil(path: &str) -> Sinyal {
    let data = RwSignal::new(Value::Null);
    let path = path.to_owned();
    spawn_local(async move {
        let val = kirim(&path, None, "")
            .await
            .unwrap_or_else(|error| json!({"error":error}));
        data.try_set(val);
    });
    data
}
pub fn sesi() -> Sinyal {
    ambil("api/session")
}
pub fn masuk() -> impl IntoView {
    let loc = window().location();
    let target = format!(
        "{}{}",
        loc.pathname().unwrap_or_default(),
        loc.search().unwrap_or_default()
    );
    let path = js_sys::encode_uri_component(&target)
        .as_string()
        .unwrap_or_default();
    view! {
        <a class="btn" href=format!("/kurikulum/tim/?kembali={path}")>
            {crate::visual::ikon("lock")}
            "Masuk sebagai tim"
        </a>
    }
}
pub fn privat(tampil: fn() -> AnyView) -> impl IntoView {
    let sesi = expect_context::<Sinyal>();
    move || {
        let s = sesi.get();
        if s.is_null() {
            return view! { <p class="panel">"Memeriksa akses…"</p> }.into_any();
        }
        if s["user"]["must_change"] == false {
            return tampil();
        }
        view! {
            <section class="panel pintumasuk">
                <h2>"Akses tim madrasah"</h2>
                <p>"Masuk untuk membuka bahan internal dan lampiran."</p>
                {masuk()}
            </section>
        }
        .into_any()
    }
}
