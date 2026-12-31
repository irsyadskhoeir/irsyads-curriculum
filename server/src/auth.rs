use super::*;
use argon2::{Argon2, PasswordHash, PasswordHasher, PasswordVerifier, password_hash::SaltString};
use rand::{RngCore, rngs::OsRng};
use sha2::{Digest, Sha256};
use std::io::Write;

#[derive(Serialize, Clone)]
pub struct User {
    pub id: i64,
    pub username: String,
    pub name: String,
    pub role: String,
    pub active: bool,
    pub must_change: bool,
    pub revision: i64,
}
impl User {
    pub fn admin(&self) -> bool {
        self.role == "admin"
    }
    pub fn manager(&self) -> bool {
        self.admin() || self.role == "wakakur"
    }
    pub fn head(&self) -> bool {
        self.role == "kepala"
    }
}
#[derive(Clone)]
pub struct Session {
    pub user: User,
    pub key: String,
    pub csrf: String,
}
fn token(len: usize) -> String {
    let mut bytes = vec![0u8; len];
    OsRng.fill_bytes(&mut bytes);
    hex::encode(bytes)
}
fn digest(s: &str) -> String {
    hex::encode(Sha256::digest(s.as_bytes()))
}
fn hash(p: &str) -> Result<String> {
    Argon2::default()
        .hash_password(p.as_bytes(), &SaltString::generate(&mut OsRng))
        .map(|h| h.to_string())
        .map_err(internal)
}
fn valid(password: &str, encoded: &str) -> bool {
    PasswordHash::new(encoded).is_ok_and(|ph| {
        Argon2::default()
            .verify_password(password.as_bytes(), &ph)
            .is_ok()
    })
}
fn user_row(r: &rusqlite::Row<'_>) -> rusqlite::Result<User> {
    Ok(User {
        id: r.get(0)?,
        username: r.get(1)?,
        name: r.get(2)?,
        role: r.get(3)?,
        active: r.get(4)?,
        must_change: r.get(5)?,
        revision: r.get(6)?,
    })
}
const USER_COLS: &str = "u.id,u.username,u.name,u.role,u.active,u.must_change,u.revision";
pub fn find(db: &Connection, key: &str) -> Result<Option<Session>> {
    Ok(db.query_row(&format!("SELECT {USER_COLS},s.csrf FROM users u JOIN sessions s ON s.user_id=u.id WHERE u.active=1 AND s.token_hash=? AND s.expires>unixepoch()"), [key], |r| Ok(Session { user: user_row(r)?, csrf: r.get(7)?, key: key.into() })).optional()?)
}
pub fn directory(db: &Connection, admin: bool) -> Result<Vec<Value>> {
    let mut stmt = db.prepare(&format!(
        "SELECT {USER_COLS} FROM users u ORDER BY u.name COLLATE NOCASE"
    ))?;
    let mut list = vec![];
    for r in stmt.query_map([], user_row)? {
        let u = r?;
        list.push(if admin {
            json!(u)
        } else {
            json!({"id":u.id,"name":u.name,"role":u.role,"active":u.active})
        })
    }
    Ok(list)
}
pub fn from_cookie(headers: &HeaderMap) -> Option<String> {
    let value = headers
        .get(header::COOKIE)?
        .to_str()
        .ok()?
        .split(';')
        .find_map(|s| s.trim().strip_prefix("ruang_icn="))?;
    (value.len() == 64 && value.bytes().all(|x| x.is_ascii_hexdigit())).then(|| digest(value))
}
fn cookie(raw: &str, secure: bool, seconds: i32) -> HeaderValue {
    HeaderValue::from_str(&format!(
        "ruang_icn={raw}; Path=/kurikulum/; HttpOnly; SameSite=Lax; Max-Age={seconds}{}",
        if secure { "; Secure" } else { "" }
    ))
    .expect("valid cookie")
}
pub fn private_file(path: &str) -> std::io::Result<fs::File> {
    let mut f = fs::OpenOptions::new();
    f.create_new(true).write(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        f.mode(0o600);
    }
    f.open(path)
}
pub fn setup(db: &mut Connection, path: &str, reset: bool) -> Result<()> {
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let exists = tx.query_row("SELECT EXISTS(SELECT 1 FROM users)", [], |r| {
        r.get::<_, bool>(0)
    })?;
    if exists != reset {
        return Err(bad(
            "Perintah tidak sesuai status database. Periksa init atau reset-admin.",
        ));
    }
    let pass = token(14);
    let h = hash(&pass)?;
    if reset {
        tx.execute("UPDATE users SET passhash=?,active=1,must_change=1,role='admin',revision=revision+1,updated=unixepoch() WHERE username='admin'", [h])?;
        tx.execute(
            "DELETE FROM sessions WHERE user_id=(SELECT id FROM users WHERE username='admin')",
            [],
        )?;
        tx.execute("DELETE FROM failures WHERE bucket=?", [digest("admin")])?;
    } else {
        tx.execute("INSERT INTO users(username,name,role,passhash) VALUES ('admin','Administrator','admin',?)", [h])?;
    }
    let a = tx.query_row(
        &format!("SELECT {USER_COLS} FROM users u WHERE username='admin'"),
        [],
        user_row,
    )?;
    record(
        &tx,
        &a,
        None,
        if reset {
            "Pemulihan admin"
        } else {
            "Inisialisasi"
        },
        "",
        a.revision,
        None,
    )?;
    let mut file = private_file(path).map_err(internal)?;
    writeln!(file, "RUANG KURIKULUM MA ICN\nAkses administrator sementara untuk instalasi ini\n\nNama pengguna\nadmin\n\nKata sandi sementara\n{pass}\n\nGanti kata sandi saat pertama masuk. Berlaku 7 hari sejak dibuat.\nJangan bagikan berkas ini. Simpan kata sandi baru di pengelola sandi dan hapus salinan sementara setelah berhasil masuk.").map_err(internal)?;
    file.sync_all().map_err(internal)?;
    tx.commit()?;
    Ok(())
}

#[derive(Deserialize)]
pub struct Credentials {
    username: String,
    password: String,
}
const INVALID: ErrMsg = ErrMsg(
    StatusCode::UNAUTHORIZED,
    "Nama pengguna atau kata sandi salah, akun nonaktif, atau akses sementara kedaluwarsa.",
);
const RETRY: ErrMsg = ErrMsg(
    StatusCode::TOO_MANY_REQUESTS,
    "Terlalu banyak percobaan. Coba lagi dalam 10 menit.",
);
pub async fn login(
    State(app): State<App>,
    headers: HeaderMap,
    Json(body): Json<Credentials>,
) -> Result<Response> {
    let old = from_cookie(&headers);
    let username = body.username.trim().to_ascii_lowercase();
    if username.len() > 64 || body.password.len() > 512 {
        return Err(INVALID);
    }
    let _permit = app.hashes.clone().try_acquire_owned().map_err(|_| {
        ErrMsg(
            StatusCode::SERVICE_UNAVAILABLE,
            "Layanan sibuk. Silakan coba lagi.",
        )
    })?;
    let (raw, must) = app
        .db(move |db| -> Result<(String, bool)> {
            let bucket = digest(&username);
            db.execute("DELETE FROM failures WHERE stamp<=unixepoch()-600", [])?;
            let (total, attempts): (i64, i64) = db.query_row("SELECT COUNT(*),COUNT(*) FILTER (WHERE bucket=?) FROM failures", [&bucket], |r| Ok((r.get(0)?, r.get(1)?)))?;
            if total >= 150 || attempts >= 10 {
                return Err(RETRY);
            }
            let row = db.query_row("SELECT id,passhash,active,must_change,updated>unixepoch()-604800 FROM users WHERE username=?", [username], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?, r.get::<_, bool>(2)?, r.get::<_, bool>(3)?, r.get::<_, bool>(4)?))).optional()?;
            let (id, h, active, must, recent) = match row {
                Some(v) => v,
                None => (0, db.query_row("SELECT passhash FROM users LIMIT 1", [], |r| r.get(0))?, false, false, false),
            };
            if !valid(&body.password, &h) || !active || (must && !recent) {
                db.execute("INSERT INTO failures(bucket) VALUES (?)", [bucket])?;
                return Err(INVALID);
            }
            let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
            tx.execute("DELETE FROM failures WHERE bucket=?", [bucket])?;
            tx.execute("DELETE FROM sessions WHERE expires<=unixepoch() OR token_hash=?", [old])?;
            let raw = token(32);
            if tx.execute("INSERT INTO sessions(token_hash,user_id,csrf,expires) SELECT ?,id,?,unixepoch()+? FROM users WHERE id=? AND passhash=? AND active=1", params![digest(&raw), token(24), if must { 900 } else { 43200 }, id, h])? != 1 {
                return Err(INVALID);
            }
            tx.commit()?;
            Ok((raw, must))
        })
        .await?;
    Ok((
        [(
            header::SET_COOKIE,
            cookie(&raw, app.secure, if must { 900 } else { 43200 }),
        )],
        Json(json!({"must_change":must})),
    )
        .into_response())
}
pub async fn session(Extension(s): Extension<Session>) -> Json<Value> {
    Json(json!({"user":s.user,"csrf":s.csrf}))
}
pub async fn logout(State(app): State<App>, Extension(s): Extension<Session>) -> Result<Response> {
    app.db(move |db| {
        db.execute("DELETE FROM sessions WHERE token_hash=?", [s.key])?;
        Ok(())
    })
    .await?;
    Ok((
        [(header::SET_COOKIE, cookie("", app.secure, 0))],
        Json(json!({"ok":true})),
    )
        .into_response())
}
#[derive(Deserialize)]
pub struct Change {
    current: String,
    new_password: String,
}
pub async fn password(
    State(app): State<App>,
    Extension(s): Extension<Session>,
    Json(p): Json<Change>,
) -> Result<Response> {
    if p.current.len() > 512
        || p.new_password.trim().chars().count() < 12
        || p.new_password.len() > 256
        || p.new_password == p.current
    {
        return Err(bad(
            "Gunakan kata sandi baru minimal 12 karakter, maksimal 256 byte.",
        ));
    }
    let _permit = app.hashes.clone().acquire_owned().await.map_err(internal)?;
    let raw = app
        .db(move |db| -> Result<String> {
            let bucket = digest(&s.user.username);
            let failures: i64 = db.query_row("SELECT COUNT(*) FROM failures WHERE bucket=? AND stamp>unixepoch()-600", [&bucket], |row| row.get(0))?;
            if failures >= 10 {
                return Err(RETRY);
            }
            let h: String = db.query_row("SELECT passhash FROM users WHERE id=?", [s.user.id], |r| r.get(0))?;
            if !valid(&p.current, &h) {
                db.execute("INSERT INTO failures(bucket) VALUES (?)", [&bucket])?;
                return Err(bad("Kata sandi saat ini salah."));
            }
            let newhash = hash(&p.new_password)?;
            let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
            let u = find(&tx, &s.key)?.ok_or(UNAUTH)?.user;
            if tx.execute("UPDATE users SET passhash=?,must_change=0,revision=revision+1,updated=unixepoch() WHERE id=? AND passhash=?", params![newhash, u.id, h])? != 1 {
                return Err(CONFLICT);
            }
            tx.execute("DELETE FROM failures WHERE bucket=?", [bucket])?;
            tx.execute("DELETE FROM sessions WHERE user_id=?", [u.id])?;
            let raw = token(32);
            tx.execute("INSERT INTO sessions VALUES(?,?,?,unixepoch()+43200)", params![digest(&raw), u.id, token(24)])?;
            record(&tx, &u, None, "Mengganti kata sandi", "", u.revision + 1, None)?;
            tx.commit()?;
            Ok(raw)
        })
        .await?;
    Ok((
        [(header::SET_COOKIE, cookie(&raw, app.secure, 43200))],
        Json(json!({"ok":true})),
    )
        .into_response())
}

fn role_ok(s: &str) -> bool {
    matches!(s, "admin" | "kepala" | "wakakur" | "koordinator" | "guru")
}
fn name_ok(name: &str) -> bool {
    (2..=90).contains(&name.trim().chars().count()) && !name.chars().any(char::is_control)
}
#[derive(Deserialize)]
pub struct NewUser {
    username: String,
    name: String,
    role: String,
}
pub async fn create(
    State(app): State<App>,
    Extension(s): Extension<Session>,
    Json(body): Json<NewUser>,
) -> Result<Json<Value>> {
    if !s.user.admin() {
        return Err(FORBID);
    }
    let login = body.username.trim().to_ascii_lowercase();
    if !(3..=40).contains(&login.len())
        || !login
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || b".-_".contains(&c))
        || !name_ok(&body.name)
        || !role_ok(&body.role)
    {
        return Err(bad(
            "Periksa nama, peran dan nama pengguna. Gunakan 3–40 huruf, angka, titik, tanda hubung atau garis bawah.",
        ));
    }
    let temp = token(12);
    let val = temp.clone();
    let ph = tokio::task::spawn_blocking(move || hash(&val))
        .await
        .map_err(internal)??;
    app.write(s, move |db, a| {
        if !a.admin() {
            return Err(FORBID);
        }
        if db.execute(
            "INSERT OR IGNORE INTO users(username,name,role,passhash) VALUES (?,?,?,?)",
            params![login, body.name.trim(), body.role, ph],
        )? != 1
        {
            return Err(bad("Nama pengguna sudah terdaftar."));
        }
        let id = db.last_insert_rowid();
        record(
            db,
            a,
            None,
            "Membuat akun",
            &format!("{login} / {}", body.role),
            1,
            None,
        )?;
        Ok(Json(json!({"id":id,"username":login,"temporary":temp})))
    })
    .await
}
#[derive(Deserialize)]
pub struct AdminAction {
    revision: i64,
    action: String,
    role: Option<String>,
    name: Option<String>,
}
pub async fn manage(
    State(app): State<App>,
    Extension(s): Extension<Session>,
    Path(id): Path<i64>,
    Json(b): Json<AdminAction>,
) -> Result<Json<Value>> {
    if !s.user.admin() || s.user.id == id {
        return Err(FORBID);
    }
    let pair = if b.action == "reset" {
        Some(
            tokio::task::spawn_blocking(|| {
                let pass = token(12);
                hash(&pass).map(|h| (pass, h))
            })
            .await
            .map_err(internal)??,
        )
    } else {
        None
    };
    app.write(s, move |db, a| {
        if !a.admin() || a.id == id {
            return Err(FORBID);
        }
        let u = db.query_row(&format!("SELECT {USER_COLS} FROM users u WHERE u.id=?"), [id], user_row).optional()?.ok_or(ABSENT)?;
        if u.revision != b.revision {
            return Err(CONFLICT);
        }
        let mut role = u.role.clone();
        let mut name = u.name.clone();
        let mut active = u.active;
        let label = match b.action.as_str() {
            "reset" => {
                if !active {
                    return Err(bad("Aktifkan akun terlebih dahulu."));
                }
                "Mengatur ulang kata sandi"
            }
            "enable" => {
                active = true;
                "Mengaktifkan akun"
            }
            "disable" => {
                active = false;
                "Menonaktifkan akun"
            }
            "edit" => {
                name = b.name.unwrap_or(name).trim().to_string();
                role = b.role.unwrap_or(role);
                if !name_ok(&name) || !role_ok(&role) {
                    return Err(bad("Nama atau peran tidak valid."));
                }
                "Mengubah akun"
            }
            _ => return Err(bad("Tindakan akun tidak dikenal.")),
        };
        let (temp, ph) = pair.unzip();
        db.execute("UPDATE users SET name=?,role=?,active=?,passhash=COALESCE(?,passhash),must_change=CASE WHEN ? THEN 1 ELSE must_change END,revision=revision+1,updated=CASE WHEN ? THEN unixepoch() ELSE updated END WHERE id=?", params![name, role, active, ph, temp.is_some(), temp.is_some(), id])?;
        db.execute("DELETE FROM sessions WHERE user_id=?", [id])?;
        if temp.is_some() {
            db.execute("DELETE FROM failures WHERE bucket=?", [digest(&u.username)])?;
        }
        record(db, a, None, label, &format!("{} / {role}", u.username), b.revision + 1, None)?;
        Ok(Json(json!({"username":u.username,"temporary":temp})))
    })
    .await
}
