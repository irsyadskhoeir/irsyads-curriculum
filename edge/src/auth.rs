//! Cookie dan basis data hanya untuk modul baru. Sesi layanan lain diabaikan.
use super::*;
use argon2::{Argon2, PasswordHash, PasswordHasher, PasswordVerifier, password_hash::SaltString};
use sha2::{Digest, Sha256};

pub const COOKIE: &str = "ruang_icn";
const INVALID: ErrMsg = ErrMsg(
    StatusCode::UNAUTHORIZED,
    "Akun atau sandi salah, nonaktif, atau kedaluwarsa.",
);
fn random() -> Result<String> {
    let mut b = [0u8; 32];
    getrandom::getrandom(&mut b).map_err(|_| UNAVAILABLE)?;
    Ok(hex::encode(b))
}
fn digest(s: &str) -> String {
    hex::encode(Sha256::digest(s.as_bytes()))
}
fn hash(s: &str) -> Result<String> {
    let mut bytes = [0u8; 16];
    getrandom::getrandom(&mut bytes).map_err(|_| UNAVAILABLE)?;
    let salt = SaltString::encode_b64(&bytes).map_err(|_| UNAVAILABLE)?;
    Argon2::default()
        .hash_password(s.as_bytes(), &salt)
        .map(|h| h.to_string())
        .map_err(|_| UNAVAILABLE)
}
pub fn session_key(req: &Request) -> Result<String> {
    let headers = req.headers().get("Cookie")?.unwrap_or_default();
    let mut parts = headers
        .split(';')
        .filter_map(|s| s.trim().split_once('='))
        .filter(|(name, _)| *name == COOKIE);
    match (parts.next(), parts.next()) {
        (Some((_, v)), None) if v.len() == 64 && v.bytes().all(|b| b.is_ascii_hexdigit()) => {
            Ok(digest(v))
        }
        _ => Ok(String::new()),
    }
}
/// Asal permintaan dari Cloudflare. Hanya hash-nya yang disimpan untuk membatasi percobaan.
pub fn source(req: &Request) -> Result<String> {
    Ok(digest(
        &req.headers().get("CF-Connecting-IP")?.unwrap_or_default(),
    ))
}
fn response(v: &Value, raw: &str, seconds: u32) -> Result<Response> {
    let mut r = Response::from_json(v)?;
    r.headers_mut().set(
        "Set-Cookie",
        &format!(
            "{COOKIE}={raw}; Path=/kurikulum; HttpOnly; Secure; SameSite=Lax; Max-Age={seconds}"
        ),
    )?;
    Ok(r)
}
fn field<'a>(v: &'a Value, key: &str) -> Result<&'a str> {
    v[key].as_str().ok_or(bad("Lengkapi isian akun."))
}
#[derive(Deserialize)]
struct Row {
    data: String,
    passhash: String,
    temporary_until: i64,
}
#[derive(Deserialize)]
struct Active {
    data: String,
    csrf: String,
}
impl Board {
    pub fn active(&self, key: &str) -> Result<Option<(User, String)>> {
        if key.is_empty() {
            return Ok(None);
        }
        let session = self
            .0
            .exec(
                "SELECT p.data,s.csrf FROM sessions s JOIN people p ON p.id=s.person
           WHERE token_hash=? AND expires>unixepoch() AND json_extract(p.data,'$.active')=1
           AND (temporary_until=0 OR temporary_until>unixepoch())",
                vec![key.into()],
            )?
            .to_array::<Active>()?
            .pop();
        session
            .map(|r| Ok((serde_json::from_str(&r.data)?, r.csrf)))
            .transpose()
    }
    /// Batas dihitung per akun dari satu asal, per asal, lalu per akun dari semua asal.
    /// Orang luar tidak dapat mengunci seluruh tim dari satu alamat.
    pub fn check_password(&self, username: &str, password: &str, source: &str) -> Result<User> {
        let account_key = digest(username);
        let buckets = [
            (format!("{account_key}:{source}"), 10),
            (format!("asal:{source}"), 60),
            (account_key.clone(), 100),
        ];
        self.0
            .exec("DELETE FROM failures WHERE stamp<=unixepoch()-600", None)?;
        for (bucket, limit) in &buckets {
            if self.number(
                "SELECT count(*) AS n FROM failures WHERE bucket=?",
                vec![bucket.clone().into()],
            )? >= *limit
            {
                return Err(ErrMsg(
                    StatusCode::TOO_MANY_REQUESTS,
                    "Terlalu banyak percobaan. Tunggu 10 menit.",
                ));
            }
        }
        let account = self
            .0
            .exec(
                "SELECT data,passhash,temporary_until FROM people WHERE username=?",
                vec![username.into()],
            )?
            .to_array::<Row>()?
            .pop();
        let fallback = self
            .0
            .exec(
                "SELECT data,passhash,temporary_until FROM people ORDER BY id LIMIT 1",
                None,
            )?
            .one::<Row>()?;
        let row = account.as_ref().unwrap_or(&fallback);
        let encoded = PasswordHash::new(&row.passhash).map_err(|_| UNAVAILABLE)?;
        let user: User = serde_json::from_str(&row.data)?;
        if password.len() > 512
            || Argon2::default()
                .verify_password(password.as_bytes(), &encoded)
                .is_err()
            || account.is_none()
            || !user.active
            || (user.must_change
                && row.temporary_until <= self.number("SELECT unixepoch() AS n", vec![])?)
        {
            for (bucket, _) in buckets {
                self.0.exec(
                    "INSERT INTO failures(bucket) VALUES(?)",
                    vec![bucket.into()],
                )?;
            }
            return Err(INVALID);
        }
        self.forgive(username)?;
        Ok(user)
    }
    fn forgive(&self, username: &str) -> Result<()> {
        self.0.exec(
            "DELETE FROM failures WHERE substr(bucket,1,64)=?",
            vec![digest(username).into()],
        )?;
        Ok(())
    }
    fn issue(&self, u: &User, old: &str) -> Result<Response> {
        let raw = random()?;
        let life = if u.must_change { 900u32 } else { 43200 };
        self.0.exec(
            "DELETE FROM sessions WHERE expires<=unixepoch() OR token_hash=?",
            vec![old.into()],
        )?;
        self.0.exec(
            "INSERT INTO sessions(token_hash,person,csrf,expires) VALUES(?,?,?,unixepoch()+?)",
            vec![
                digest(&raw).into(),
                u.id.into(),
                random()?.into(),
                i64::from(life).into(),
            ],
        )?;
        response(&json!({"must_change":u.must_change}), &raw, life)
    }
    pub fn login(&self, key: &str, b: &Value, env: &Env, source: &str) -> Result<Response> {
        let username = field(b, "username")?.trim().to_ascii_lowercase();
        let password = field(b, "password")?;
        if username.len() > 40 {
            return Err(INVALID);
        }
        if self.number("SELECT count(*) AS n FROM people", vec![])? == 0 {
            let initial = env.secret("KURIKULUM_ADMIN_AWAL")?.to_string();
            if initial.len() < 32 || initial.len() > 256 {
                return Err(UNAVAILABLE);
            }
            self.add("admin", "Administrator", "admin", &initial)?;
        }
        let u = self.check_password(&username, password, source)?;
        self.issue(&u, key)
    }
    pub fn logout(&self, key: &str) -> Result<Response> {
        self.0
            .exec("DELETE FROM sessions WHERE token_hash=?", vec![key.into()])?;
        response(&json!({"ok":true}), "", 0)
    }
    pub fn password(&self, u: &User, b: &Value, source: &str) -> Result<Response> {
        let current = field(b, "current")?;
        let new = field(b, "new_password")?;
        if new.trim().chars().count() < 12 || new.len() > 256 || new == current {
            return Err(bad(
                "Gunakan sandi baru 12 karakter atau lebih, maksimal 256 byte.",
            ));
        }
        self.check_password(&u.username, current, source)
            .map_err(|e| {
                if e.0 == StatusCode::UNAUTHORIZED {
                    bad("Kata sandi saat ini salah.")
                } else {
                    e
                }
            })?;
        let mut u = u.clone();
        u.must_change = false;
        u.revision += 1;
        self.0.exec(
            "UPDATE people SET data=?,passhash=?,temporary_until=0 WHERE id=?",
            vec![
                serde_json::to_string(&u)?.into(),
                hash(new)?.into(),
                u.id.into(),
            ],
        )?;
        self.0
            .exec("DELETE FROM sessions WHERE person=?", vec![u.id.into()])?;
        self.issue(&u, "")
    }
    fn add(&self, username: &str, name: &str, role: &str, password: &str) -> Result<User> {
        if !(3..=40).contains(&username.len())
            || !username
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
        {
            return Err(bad("Periksa nama pengguna."));
        }
        if self.number(
            "SELECT count(*) AS n FROM people WHERE username=?",
            vec![username.into()],
        )? > 0
        {
            return Err(bad("Nama pengguna sudah dipakai."));
        }
        let id = self.number("SELECT coalesce(max(id),0)+1 AS n FROM people", vec![])?;
        let u = User {
            id,
            username: username.into(),
            name: name.into(),
            role: role.into(),
            active: true,
            revision: 1,
            must_change: true,
        };
        self.0.exec("INSERT INTO people(id,username,data,passhash,temporary_until) VALUES(?,?,?,?,unixepoch()+604800)",vec![id.into(),username.into(),serde_json::to_string(&u)?.into(),hash(password)?.into()])?;
        Ok(u)
    }
    pub fn manage(&self, admin: &User, id: Option<i64>, b: &Value) -> Result<Value> {
        if !admin.admin() || id == Some(admin.id) {
            return Err(FORBID);
        }
        let action = if id.is_some() {
            field(b, "action")?
        } else {
            "create"
        };
        let (name, role) = if matches!(action, "edit" | "create") {
            let name = field(b, "name")?.trim();
            let role = field(b, "role")?;
            if !(2..=90).contains(&name.chars().count())
                || name.chars().any(char::is_control)
                || !matches!(
                    role,
                    "admin" | "kepala" | "koordinator" | "wakakur" | "guru"
                )
            {
                return Err(bad("Periksa nama dan peran."));
            }
            (name, role)
        } else {
            ("", "")
        };
        let temp = random()?[..24].to_owned();
        let (u, label) = if let Some(id) = id {
            let mut u = self
                .rows::<User>("SELECT data FROM people WHERE id=?", vec![id.into()])?
                .pop()
                .ok_or(ABSENT)?;
            if b["revision"].as_i64() != Some(u.revision) {
                return Err(CONFLICT);
            }
            let peran_lama = u.role.clone();
            let aktif_lama = u.active;
            let label = match action {
                "edit" => {
                    u.name = name.into();
                    u.role = role.into();
                    "Mengubah akun"
                }
                "enable" => {
                    u.active = true;
                    "Mengaktifkan akun"
                }
                "disable" => {
                    u.active = false;
                    "Menonaktifkan akun"
                }
                "reset" if u.active => {
                    u.must_change = true;
                    self.0.exec("UPDATE people SET passhash=?,temporary_until=unixepoch()+604800 WHERE id=?",vec![hash(&temp)?.into(),id.into()])?;
                    self.forgive(&u.username)?;
                    "Mengatur ulang sandi"
                }
                _ => return Err(FORBID),
            };
            if u.role != peran_lama || u.active != aktif_lama {
                self.cabut_akses_buku(admin, id)?;
            }
            u.revision += 1;
            self.0.exec(
                "UPDATE people SET data=? WHERE id=?",
                vec![serde_json::to_string(&u)?.into(), id.into()],
            )?;
            self.0
                .exec("DELETE FROM sessions WHERE person=?", vec![id.into()])?;
            (u, label)
        } else {
            (
                self.add(
                    &field(b, "username")?.trim().to_ascii_lowercase(),
                    name,
                    role,
                    &temp,
                )?,
                "Membuat akun",
            )
        };
        let event = json!({"name":admin.name,"role":admin.role,"action":label,"note":u.username,"revision":u.revision,"stamp":self.number("SELECT unixepoch() AS n",vec![])?});
        self.0.exec(
            "INSERT INTO events(entry,data) VALUES(NULL,?)",
            vec![event.to_string().into()],
        )?;
        Ok(
            json!({"username":u.username,"temporary":matches!(action,"create"|"reset").then_some(temp)}),
        )
    }
}
