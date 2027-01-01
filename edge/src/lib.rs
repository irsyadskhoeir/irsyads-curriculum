//! Cloudflare Workers. Hanya memegang rute /kurikulum/*.
//! Tidak membaca cookie, sesi, rute, atau binding situs lama.
use http::StatusCode;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
mod auth;
use worker::wasm_bindgen;
use worker::{
    Context, DurableObject, Env, Method, Request, Response, State, durable_object, event,
};
#[path = "../../shared/ajuan.rs"]
mod ajuan;
#[path = "../../shared/akademik/mod.rs"]
mod akademik;
#[path = "../../shared/cap.rs"]
mod cap;
#[path = "../../shared/identity.rs"]
mod identity;
mod kelas;
mod pengajuan;
mod perpustakaan;
#[path = "../../shared/pustaka.rs"]
mod pustaka;
#[path = "../../shared/rules.rs"]
mod rules;
mod store;
mod ttd;
#[path = "../../shared/ttd.rs"]
mod ttd_rules;
use identity::User;
use store::Board;

struct ErrMsg(StatusCode, &'static str);
type Result<T> = std::result::Result<T, ErrMsg>;
const FORBID: ErrMsg = ErrMsg(StatusCode::FORBIDDEN, "Diperlukan izin staf Curriculum.");
const UNAVAILABLE: ErrMsg = ErrMsg(
    StatusCode::SERVICE_UNAVAILABLE,
    "Layanan kurikulum belum tersedia. Coba lagi.",
);
const NO_SEED: ErrMsg = ErrMsg(
    StatusCode::SERVICE_UNAVAILABLE,
    "Data awal belum tersedia di penyimpanan. Hubungi administrator.",
);
const ABSENT: ErrMsg = ErrMsg(StatusCode::NOT_FOUND, "Data tidak ditemukan.");
const CONFLICT: ErrMsg = ErrMsg(
    StatusCode::CONFLICT,
    "Catatan berubah. Muat ulang sebelum menyimpan.",
);
const UNAUTH: ErrMsg = ErrMsg(
    StatusCode::UNAUTHORIZED,
    "Silakan masuk menggunakan akun Curriculum.",
);
fn bad(message: &'static str) -> ErrMsg {
    ErrMsg(StatusCode::UNPROCESSABLE_ENTITY, message)
}
impl From<worker::Error> for ErrMsg {
    fn from(_: worker::Error) -> Self {
        UNAVAILABLE
    }
}
impl From<serde_json::Error> for ErrMsg {
    fn from(_: serde_json::Error) -> Self {
        bad("Data tidak dapat dibaca.")
    }
}
fn finish(r: Result<Response>) -> worker::Result<Response> {
    let mut response = match r {
        Ok(r) => r,
        Err(ErrMsg(status, msg)) => {
            Response::from_json(&json!({"error":msg}))?.with_status(status.as_u16())
        }
    };
    let h = response.headers_mut();
    h.set("Cache-Control", "private, no-store")?;
    h.set("X-Content-Type-Options", "nosniff")?;
    h.set("Referrer-Policy", "no-referrer")?;
    h.set("X-Robots-Tag", "noindex, nofollow")?;
    h.set(
        "Content-Security-Policy",
        "default-src 'none'; frame-ancestors 'none'",
    )?;
    Ok(response)
}

async fn file(env: &Env, key: &str) -> Result<Response> {
    let mime = match key.rsplit('.').next() {
        Some("json") => "application/json",
        Some("pdf") => "application/pdf",
        Some("zip") => "application/zip",
        Some("webp") => "image/webp",
        _ => return Err(ABSENT),
    };
    let obj = env
        .bucket("BAHAN")?
        .get(key)
        .execute()
        .await?
        .ok_or(ABSENT)?;
    let mut response = Response::from_stream(obj.body().ok_or(ABSENT)?.stream()?)?;
    response.headers_mut().set("Content-Type", mime)?;
    Ok(response)
}

#[event(fetch)]
pub async fn fetch(req: Request, env: Env, _ctx: Context) -> worker::Result<Response> {
    let path = req.path();
    if path == "/kurikulum" {
        let mut url = req.url()?;
        url.set_path("/kurikulum/");
        return Response::redirect_with_status(url, 308);
    }
    let Some(s) = path.strip_prefix("/kurikulum/") else {
        return Response::error("Tidak ditemukan", 404);
    };
    // Buku ditolak di sini untuk semua metode, sebelum sesi atau R2 disentuh.
    if let Some(name) = s.strip_prefix("api/media/")
        && !pustaka::media_boleh(name)
    {
        return finish(Err(ABSENT));
    }
    if s.starts_with("api/") {
        let stub = env
            .durable_object("TIM")?
            .id_from_name("kurikulum-ma-icn")?
            .get_stub()?;
        return stub.fetch_with_request(req).await;
    }
    if !matches!(req.method(), Method::Get | Method::Head) {
        return finish(Err(FORBID));
    }
    if matches!(s, "profil.json" | "potret.webp") {
        return finish(file(&env, &format!("publik/{s}")).await);
    }
    let mut url = req.url()?;
    if s.is_empty() || s.ends_with('/') {
        url.set_path(&format!("{path}index.html"))
    }
    let assets = env.assets("ASSETS")?;
    let mut response = assets.fetch(url.as_str(), None).await?;
    if response.status_code() == 404 {
        // SOP baru dari GitHub belum punya berkas HTML sendiri.
        let sop = s.strip_prefix("sop/").is_some_and(|slug| {
            let slug = slug.trim_end_matches('/');
            !slug.is_empty()
                && slug
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        });
        if !s.ends_with('/') && !s.contains('.') {
            url.set_path(&format!("{path}/index.html"));
            if sop || assets.fetch(url.as_str(), None).await?.status_code() == 200 {
                url.set_path(&format!("{path}/"));
                return Response::redirect_with_status(url, 308);
            }
        } else if sop {
            url.set_path("/kurikulum/sop/index.html");
            response = assets.fetch(url.as_str(), None).await?;
        }
    }
    if response.status_code() == 404 {
        url.set_path("/kurikulum/404.html");
        response = assets
            .fetch(url.as_str(), None)
            .await?
            .with_status(StatusCode::NOT_FOUND.as_u16());
    }
    // Headers dari ASSETS hanya-baca. Salin sebelum menambahkan CSP dan aturan cache.
    let mutable_headers = response.headers().clone();
    let (builder, body) = response.into_parts();
    let mut response = builder.with_headers(mutable_headers).body(body);
    let hash = response.status_code() == 200
        && !s.contains('/')
        && s.contains('-')
        && [".css", ".wasm", ".js", ".svg"]
            .iter()
            .any(|e| s.ends_with(e));
    let headers = response.headers_mut();
    headers.set(
        "Cache-Control",
        if hash {
            "public, max-age=31536000, immutable"
        } else if s.starts_with("seni/") || s.starts_with("fonts/") {
            "public, max-age=86400"
        } else {
            "no-cache"
        },
    )?;
    headers.set("X-Content-Type-Options", "nosniff")?;
    headers.set("Referrer-Policy", "strict-origin-when-cross-origin")?;
    headers.set("Content-Security-Policy","default-src 'self'; script-src 'self' 'unsafe-inline' 'wasm-unsafe-eval'; style-src 'self' 'unsafe-inline'; img-src 'self' data:; object-src 'none'; base-uri 'none'; frame-ancestors 'none'; form-action 'self'; connect-src 'self' https://raw.githubusercontent.com")?;
    Ok(response)
}

#[durable_object]
pub struct RuangTim {
    state: State,
    env: Env,
}
impl DurableObject for RuangTim {
    fn new(state: State, env: Env) -> Self {
        Self { state, env }
    }
    async fn fetch(&self, req: Request) -> worker::Result<Response> {
        finish(self.handle(req).await)
    }
}
impl RuangTim {
    async fn handle(&self, mut req: Request) -> Result<Response> {
        let path = req.path();
        let path = path.strip_prefix("/kurikulum/").ok_or(ABSENT)?;
        let origin = req.url()?.origin().ascii_serialization();
        let write = match req.method() {
            Method::Get => false,
            Method::Post => true,
            _ => return Err(FORBID),
        };
        if write
            && (req.headers().get("x-ruang")?.as_deref() != Some("kurikulum-v1")
                || req
                    .headers()
                    .get("sec-fetch-site")?
                    .is_some_and(|s| s != "same-origin" && s != "none")
                || req.headers().get("origin")?.is_some_and(|s| s != origin))
        {
            return Err(FORBID);
        }
        let storage = self.state.storage();
        let db = Board(storage.sql());
        db.init()?;
        if !write && path == "api/ttd/cek" {
            let k = req
                .url()?
                .query_pairs()
                .find(|(name, _)| name == "k")
                .map(|(_, val)| val.into_owned())
                .unwrap_or_default();
            return Ok(Response::from_json(&db.ttd_cek(&k)?)?);
        }
        let ttd_upload_id = if write {
            path.strip_prefix("api/ttd/")
                .and_then(|s| s.strip_suffix("/berkas"))
                .and_then(|s| s.parse::<i64>().ok())
        } else {
            None
        };
        let body = if write && ttd_upload_id.is_none() {
            if req
                .headers()
                .get("content-length")?
                .and_then(|v| v.parse::<usize>().ok())
                .is_none_or(|s| s > 49152)
            {
                return Err(bad("Permintaan terlalu besar."));
            }
            let bytes = req.bytes().await?;
            if bytes.len() > 49152 {
                return Err(bad("Permintaan terlalu besar."));
            }
            serde_json::from_slice::<Value>(&bytes)?
        } else {
            Value::Null
        };
        let key = auth::session_key(&req)?;
        if write && path == "api/login" {
            return db.login(&key, &body, &self.env, &auth::source(&req)?);
        }
        let Some((user, csrf)) = db.active(&key)? else {
            if !write && path == "api/session" {
                return Ok(Response::from_json(&json!({}))?);
            }
            return Err(UNAUTH);
        };
        if write && req.headers().get("x-csrf-token")?.as_deref() != Some(&csrf) {
            return Err(FORBID);
        }
        match (write, path) {
            (false, "api/session") => {
                return Ok(Response::from_json(&json!({"user":user,"csrf":csrf}))?);
            }
            (true, "api/password") => return db.password(&user, &body, &auth::source(&req)?),
            (true, "api/logout") => return db.logout(&key),
            _ if user.must_change => return Err(FORBID),
            (false, _) if path.starts_with("api/media/") => {
                return file(&self.env, &path[4..]).await;
            }
            _ => (),
        }
        if path == "api/akademik" {
            if !write {
                return Err(FORBID);
            }
            let mut reason = None;
            let value = storage
                .transaction_sync(|| {
                    akademik::proses(&db, &user, body).map_err(|e| {
                        reason = Some(e);
                        worker::Error::RustError("Transaksi kelas dibatalkan".into())
                    })
                })
                .map_err(|_| reason.unwrap_or(UNAVAILABLE))?;
            return Ok(Response::from_json(&value)?);
        }
        if let Some(id) = ttd_upload_id {
            return self.ttd_berkas(&user, &key, &csrf, id, req).await;
        }
        if path == "api/ttd" {
            if !write {
                return Ok(Response::from_json(&db.ttd_list(&user)?)?);
            }
            let mut reason = None;
            let value = storage
                .transaction_sync(|| {
                    db.ttd_create(&user, body).map_err(|e| {
                        reason = Some(e);
                        worker::Error::RustError("Pembuatan TTD dibatalkan".into())
                    })
                })
                .map_err(|_| reason.unwrap_or(UNAVAILABLE))?;
            return Ok(Response::from_json(&value)?);
        }
        if let Some(rest) = path.strip_prefix("api/ttd/") {
            if let Ok(id) = rest.parse::<i64>() {
                if !write {
                    return Ok(Response::from_json(&db.ttd_detail(&user, id)?)?);
                }
                return self
                    .ttd_aksi(&user, &key, &csrf, id, body, &origin, &auth::source(&req)?)
                    .await;
            }
            if !write {
                if let Some(id) = rest
                    .strip_suffix("/asal")
                    .and_then(|s| s.parse::<i64>().ok())
                {
                    return self.ttd_pdf(&user, &key, id, false).await;
                }
                if let Some(id) = rest
                    .strip_suffix("/akhir")
                    .and_then(|s| s.parse::<i64>().ok())
                {
                    return self.ttd_pdf(&user, &key, id, true).await;
                }
            }
            return Err(ABSENT);
        }
        if path != "api/pustaka" && !path.starts_with("api/pustaka/") && db.needs_seed()? {
            // Tanpa bahan awal, penanda impor tidak boleh tersimpan.
            let obj = self.env.bucket("BAHAN")?.get("seed.json").execute().await?;
            let obj = obj.ok_or(NO_SEED)?;
            let text = obj.body().ok_or(NO_SEED)?.text().await?;
            storage.transaction_sync(|| {
                db.seed(&text)
                    .map_err(|_| worker::Error::RustError("Data awal tidak valid".into()))
            })?;
        }
        // Periksa kembali sesi setelah menunggu R2.
        let (fresh, token) = db.active(&key)?.ok_or(UNAUTH)?;
        if fresh.revision != user.revision || token != csrf {
            return Err(UNAUTH);
        }
        let since = req
            .url()?
            .query_pairs()
            .find(|(k, _)| k == "since")
            .and_then(|(_, v)| v.parse().ok());
        let id = path
            .strip_prefix("api/entries/")
            .and_then(|p| p.split('/').next()?.parse::<i64>().ok());
        let ajuan = path
            .strip_prefix("api/ajuan/")
            .and_then(|p| p.parse::<i64>().ok());
        if !write {
            let buku = path
                .strip_prefix("api/pustaka/")
                .and_then(|p| p.strip_suffix("/baca"));
            if let Some(buku) = buku {
                return db.baca_buku(&user, buku, &self.env);
            }
            let value = match path {
                "api/board" => db.board(&user, since)?,
                "api/ajuan" => db.daftar_ajuan(&user)?,
                "api/pustaka" => db.katalog_buku(&user, &self.env)?,
                _ if ajuan.is_some() => db.rincian_ajuan(&user, ajuan.unwrap_or_default())?,
                _ if id.is_some_and(|n| path == format!("api/entries/{n}/history")) => {
                    db.history(id.ok_or(ABSENT)?)?
                }
                _ => return Err(ABSENT),
            };
            return Ok(Response::from_json(&value)?);
        }
        let mut reason = None;
        let value = storage
            .transaction_sync(|| {
                let outcome = match path {
                    "api/users" => db.manage(&user, None, &body),
                    _ if path.starts_with("api/users/") => path
                        .trim_start_matches("api/users/")
                        .parse::<i64>()
                        .map_err(|_| ABSENT)
                        .and_then(|id| db.manage(&user, Some(id), &body)),
                    "api/entries" => db.create(&user, body),
                    "api/ajuan" => db.buat_ajuan(&user, body),
                    "api/kontak" => db.ubah_kontak(&user, body),
                    "api/pustaka" => db.atur_buku(&user, body),
                    _ if ajuan.is_some() => db.ubah_ajuan(&user, ajuan.unwrap_or_default(), body),
                    _ if id.is_some_and(|n| path == format!("api/entries/{n}")) => {
                        db.modify(&user, id.unwrap_or_default(), body)
                    }
                    _ => Err(FORBID),
                };
                outcome.map_err(|e| {
                    reason = Some(e);
                    worker::Error::RustError("Perubahan dibatalkan".into())
                })
            })
            .map_err(|_| reason.unwrap_or(UNAVAILABLE))?;
        Ok(Response::from_json(&value)?)
    }
}
