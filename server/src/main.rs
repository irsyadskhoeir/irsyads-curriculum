use axum::{
    Json, Router,
    extract::{DefaultBodyLimit, Extension, Path, Request, State},
    http::{HeaderMap, HeaderValue, Method, StatusCode, header},
    middleware::{self, Next},
    response::{IntoResponse, Redirect, Response},
    routing::{get, post},
};
use rusqlite::{Connection, OptionalExtension, TransactionBehavior, params};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{collections::HashMap, env, fs, path::PathBuf, sync::Arc, time::Duration};
use tokio::sync::Semaphore;
use tower_http::services::ServeDir;
#[path = "../../shared/ajuan.rs"]
mod ajuan;
#[path = "../../shared/akademik/mod.rs"]
mod akademik;
mod auth;
mod entries;
mod kelas;
mod pengajuan;
mod perpustakaan;
#[path = "../../shared/pustaka.rs"]
mod pustaka;
use auth::Session;
use identity::User;
#[cfg(test)]
#[path = "../../shared/cap.rs"]
mod cap;
#[path = "../../shared/identity.rs"]
mod identity;
#[path = "../../shared/rules.rs"]
mod rules;
#[cfg(test)]
#[path = "../../shared/ttd.rs"]
mod ttd_rules;

#[derive(Clone)]
struct App {
    path: Arc<PathBuf>,
    hashes: Arc<Semaphore>,
    secure: bool,
    /// ID Google Drive per nama konfigurasi. Tidak pernah dikirim sebagai data.
    drive: Arc<HashMap<String, String>>,
}
#[derive(Debug)]
struct ErrMsg(StatusCode, &'static str);
type Result<T> = std::result::Result<T, ErrMsg>;
const FORBID: ErrMsg = ErrMsg(
    StatusCode::FORBIDDEN,
    "Anda tidak memiliki izin untuk tindakan ini.",
);
const UNAUTH: ErrMsg = ErrMsg(
    StatusCode::UNAUTHORIZED,
    "Sesi berakhir. Silakan masuk lagi.",
);
const CONFLICT: ErrMsg = ErrMsg(
    StatusCode::CONFLICT,
    "Data sudah diubah pengguna lain. Salin catatan Anda lalu muat ulang versi terbaru.",
);
const ABSENT: ErrMsg = ErrMsg(StatusCode::NOT_FOUND, "Data tidak ditemukan.");
fn bad(msg: &'static str) -> ErrMsg {
    ErrMsg(StatusCode::UNPROCESSABLE_ENTITY, msg)
}
fn internal(e: impl std::fmt::Debug) -> ErrMsg {
    eprintln!("Kesalahan internal: {e:?}");
    ErrMsg(
        StatusCode::INTERNAL_SERVER_ERROR,
        "Layanan tidak dapat menyimpan atau membaca data.",
    )
}
impl From<rusqlite::Error> for ErrMsg {
    fn from(x: rusqlite::Error) -> Self {
        internal(x)
    }
}
impl From<serde_json::Error> for ErrMsg {
    fn from(x: serde_json::Error) -> Self {
        internal(x)
    }
}
impl IntoResponse for ErrMsg {
    fn into_response(self) -> Response {
        (self.0, Json(json!({"error":self.1}))).into_response()
    }
}
fn open(path: &std::path::Path) -> Result<Connection> {
    let db = Connection::open(path)?;
    db.busy_timeout(Duration::from_secs(5))?;
    db.execute_batch("PRAGMA foreign_keys=ON; PRAGMA synchronous=FULL;")?;
    Ok(db)
}
impl App {
    async fn db<T: Send + 'static>(
        &self,
        task: impl FnOnce(&mut Connection) -> Result<T> + Send + 'static,
    ) -> Result<T> {
        let path = self.path.clone();
        tokio::task::spawn_blocking(move || task(&mut open(&path)?))
            .await
            .map_err(internal)?
    }
    async fn write<T: Send + 'static>(
        &self,
        session: Session,
        task: impl FnOnce(&Connection, &User) -> Result<T> + Send + 'static,
    ) -> Result<T> {
        self.db(move |db| {
            let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
            let u = auth::find(&tx, &session.key)?.ok_or(UNAUTH)?.user;
            if u.must_change
                || u.role != session.user.role
                || u.id != session.user.id
                || u.revision != session.user.revision
            {
                return Err(FORBID);
            }
            let result = task(&tx, &u)?;
            tx.commit()?;
            Ok(result)
        })
        .await
    }
}
fn record(
    db: &Connection,
    u: &User,
    entry: Option<i64>,
    action: &str,
    note: &str,
    version: i64,
    snapshot: Option<&str>,
) -> Result<()> {
    db.execute("INSERT INTO events(entry,actor,actor_role,action,note,version,snapshot) VALUES (?,?,?,?,?,?,?)", params![entry, u.id, u.role, action, note, version, snapshot])?;
    Ok(())
}
async fn guard(State(app): State<App>, mut req: Request, next: Next) -> Result<Response> {
    let path = req.uri().path().to_string();
    let write = req.method() != Method::GET && req.method() != Method::HEAD;
    if write
        && (req.headers().get("x-ruang").and_then(|v| v.to_str().ok()) != Some("kurikulum-v1")
            || req
                .headers()
                .get("sec-fetch-site")
                .is_some_and(|v| v != "same-origin" && v != "none"))
    {
        return Err(FORBID);
    }
    // Buku ditolak untuk semua metode, meski berkasnya masih ada di direktori privat.
    if path
        .strip_prefix("/api/media/")
        .is_some_and(|nama| !pustaka::media_boleh(nama))
    {
        return Err(ABSENT);
    }
    if path == "/api/login" {
        return Ok(next.run(req).await);
    }
    let key = auth::from_cookie(req.headers());
    let session = match key {
        Some(k) => app.db(move |db| auth::find(db, &k)).await?,
        None => None,
    };
    if path == "/api/session" && session.is_none() && !write {
        return Ok(Json(json!({})).into_response());
    }
    let s = session.ok_or(UNAUTH)?;
    if s.user.must_change
        && !matches!(
            path.as_str(),
            "/api/session" | "/api/password" | "/api/logout"
        )
    {
        return Err(FORBID);
    }
    if write
        && req
            .headers()
            .get("x-csrf-token")
            .and_then(|v| v.to_str().ok())
            != Some(&s.csrf)
    {
        return Err(FORBID);
    }
    req.extensions_mut().insert(s);
    Ok(next.run(req).await)
}
async fn headers(req: Request, next: Next) -> Response {
    let path = req.uri().path();
    let static_file = path
        .strip_prefix("/kurikulum/")
        .filter(|s| !s.contains('/') && s.contains('-'))
        .is_some_and(|s| {
            [".wasm", ".css", ".js", ".svg"]
                .iter()
                .any(|ext| s.ends_with(ext))
        });
    let asset = path.starts_with("/kurikulum/fonts/") || path.starts_with("/kurikulum/seni/");
    let mut out = next.run(req).await;
    let policy = match (out.status().is_success(), static_file, asset) {
        (true, true, _) => "public, max-age=31536000, immutable",
        (true, false, true) => "public, max-age=86400",
        _ => "private, no-store",
    };
    let h = out.headers_mut();
    for (name, value) in [
        ("cache-control", policy),
        ("x-content-type-options", "nosniff"),
        ("referrer-policy", "no-referrer"),
        ("x-robots-tag", "noindex, nofollow, noarchive"),
        (
            "content-security-policy",
            "default-src 'self'; script-src 'self' 'unsafe-inline' 'wasm-unsafe-eval'; style-src 'self' 'unsafe-inline'; img-src 'self' data:; object-src 'none'; connect-src 'self' https://raw.githubusercontent.com; frame-ancestors 'none'; base-uri 'none'; form-action 'self'",
        ),
    ] {
        h.insert(name, HeaderValue::from_static(value));
    }
    out
}
fn router(app: App, dir: PathBuf, private: PathBuf) -> Router {
    let inner = Router::new()
        .route("/api/login", post(auth::login))
        .route("/api/logout", post(auth::logout))
        .route("/api/password", post(auth::password))
        .route("/api/session", get(auth::session))
        .route("/api/akademik", post(kelas::proses))
        .route("/api/users", post(auth::create))
        .route("/api/users/{id}", post(auth::manage))
        .route("/api/board", get(entries::board))
        .route("/api/entries", post(entries::create))
        .route("/api/entries/{id}", post(entries::modify))
        .route("/api/entries/{id}/history", get(entries::history))
        .route("/api/ajuan", get(pengajuan::daftar).post(pengajuan::buat))
        .route(
            "/api/ajuan/{id}",
            get(pengajuan::rincian).post(pengajuan::ubah),
        )
        .route("/api/kontak", post(pengajuan::kontak))
        .route(
            "/api/pustaka",
            get(perpustakaan::katalog).post(perpustakaan::atur),
        )
        .route("/api/pustaka/{buku}/baca", get(perpustakaan::baca))
        .nest_service("/api/media", ServeDir::new(private.join("media")))
        .layer(DefaultBodyLimit::max(48 * 1024))
        .layer(middleware::from_fn_with_state(app.clone(), guard))
        .with_state(app)
        .route_service(
            "/profil.json",
            tower_http::services::ServeFile::new(private.join("publik/profil.json")),
        )
        .route_service(
            "/potret.webp",
            tower_http::services::ServeFile::new(private.join("publik/potret.webp")),
        )
        .route_service(
            "/",
            tower_http::services::ServeFile::new(dir.join("index.html")),
        )
        .fallback_service(tower_http::compression::Compression::new(ServeDir::new(
            dir,
        )));
    Router::new()
        .route("/", get(|| async { Redirect::temporary("/kurikulum/") }))
        .route(
            "/kurikulum",
            get(|| async { Redirect::permanent("/kurikulum/") }),
        )
        .route("/healthz", get(|| async { StatusCode::NO_CONTENT }))
        .nest("/kurikulum/", inner)
        .layer(middleware::from_fn(headers))
}
fn init(path: &std::path::Path) -> Result<Connection> {
    let mut db = open(path)?;
    db.execute_batch("PRAGMA journal_mode=WAL;")?;
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    tx.execute_batch(include_str!("schema.sql"))?;
    tx.execute_batch(akademik::SKEMA)?;
    let seed =
        PathBuf::from(env::var("RUANG_PRIVATE").unwrap_or("private".into())).join("seed.json");
    if seed.is_file() && tx.execute("INSERT OR IGNORE INTO markers VALUES ('R36a',1)", [])? == 1 {
        let text = fs::read_to_string(seed).map_err(internal)?;
        entries::seed(&tx, &text)?
    }
    tx.commit()?;
    Ok(db)
}
#[tokio::main]
async fn main() -> std::result::Result<(), Box<dyn std::error::Error>> {
    let root = PathBuf::from(env::var("RUANG_DATA").unwrap_or("data".into()));
    fs::create_dir_all(&root)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&root, fs::Permissions::from_mode(0o700))?;
    }
    let path = root.join("kurikulum.sqlite3");
    let mut db = init(&path).map_err(|e| e.1)?;
    let args: Vec<_> = env::args().collect();
    match args.get(1).map(String::as_str) {
        Some("init") | Some("reset-admin") => {
            let file = args
                .get(2)
                .ok_or("Tentukan berkas baru untuk akses sementara.")?;
            auth::setup(&mut db, file, args[1] == "reset-admin").map_err(|e| e.1)?;
            println!("Berkas akses sementara tersimpan.");
            return Ok(());
        }
        Some("backup") => {
            let file = args.get(2).ok_or("Tentukan berkas cadangan baru.")?;
            auth::private_file(file)?;
            db.backup("main", file, None)?;
            println!("Cadangan selesai.");
            return Ok(());
        }
        Some("serve") | None => {}
        _ => return Err("Perintah tersedia: init, reset-admin, serve, backup".into()),
    }
    if db.query_row(
        "SELECT count(*) FROM users WHERE role='admin' AND active=1",
        [],
        |r| r.get::<_, i64>(0),
    )? == 0
    {
        return Err("Jalankan init sebelum melayani pengguna.".into());
    }
    drop(db);
    let dir = PathBuf::from(env::var("RUANG_STATIC").unwrap_or("rilis/kurikulum".into()));
    if !dir.join("index.html").is_file() {
        return Err("Aset portal tidak tersedia. Jalankan Trunk dan kemas.".into());
    }
    let private = PathBuf::from(env::var("RUANG_PRIVATE").unwrap_or("private".into()));
    if private.is_dir() && private.canonicalize()?.starts_with(dir.canonicalize()?) {
        return Err("Materi internal harus di luar aset publik.".into());
    }
    if root.canonicalize()?.starts_with(dir.canonicalize()?) {
        return Err("Direktori data harus di luar aset.".into());
    }
    let local = args.iter().any(|s| s == "--local-http");
    let host = if local {
        "127.0.0.1"
    } else if env::var("RUANG_BIND").as_deref() == Ok("0.0.0.0")
        || args.iter().any(|s| s == "--cloud")
    {
        "0.0.0.0"
    } else {
        "127.0.0.1"
    };
    let port = env::var("PORT").unwrap_or("3100".into()).parse::<u16>()?;
    let listener = tokio::net::TcpListener::bind((host, port)).await?;
    eprintln!("Ruang Kurikulum aktif di {host}:{port}/kurikulum/");
    axum::serve(
        listener,
        router(
            App {
                path: Arc::new(path),
                hashes: Arc::new(Semaphore::new(4)),
                secure: !local,
                drive: Arc::new(
                    pustaka::BUKU
                        .iter()
                        .filter_map(|(_, nama)| Some(((*nama).into(), env::var(nama).ok()?)))
                        .collect(),
                ),
            },
            dir,
            private,
        ),
    )
    .with_graceful_shutdown(async {
        let _ = tokio::signal::ctrl_c().await;
    })
    .await?;
    Ok(())
}

#[cfg(test)]
mod tests;
