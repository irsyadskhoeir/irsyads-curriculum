//! Penyimpanan ajuan pada server lokal. Aturannya ada di `shared/ajuan.rs`.
use super::*;
use ajuan::{Ajuan, Kontak};

fn baris<T: serde::de::DeserializeOwned>(
    db: &Connection,
    sql: &str,
    p: impl rusqlite::Params,
) -> Result<Vec<T>> {
    db.prepare(sql)?
        .query_map(p, |r| r.get::<_, String>(0))?
        .map(|s| Ok(serde_json::from_str(&s?)?))
        .collect()
}
fn waktu(db: &Connection) -> Result<i64> {
    Ok(db.query_row("SELECT unixepoch()", [], |r| r.get(0))?)
}
fn ambil(db: &Connection, id: i64) -> Result<Ajuan> {
    baris(db, "SELECT data FROM ajuan WHERE id=?", [id])?
        .pop()
        .ok_or(ABSENT)
}
fn catat(db: &Connection, u: &User, a: &Ajuan, label: &str, catatan: &str) -> Result<Json<Value>> {
    let data = ajuan::peristiwa(u, a, label, catatan, waktu(db)?).to_string();
    db.execute(
        "INSERT INTO ajuan_log(ajuan,data) VALUES(?,?)",
        params![a.id, data],
    )?;
    Ok(Json(ajuan::baris(u, a)))
}
pub async fn daftar(
    State(app): State<App>,
    Extension(s): Extension<Session>,
) -> Result<Json<Value>> {
    app.db(move |db| {
        let u = &s.user;
        let daftar = baris::<Ajuan>(db, "SELECT data FROM ajuan ORDER BY id DESC LIMIT 1000", [])?
            .iter()
            .filter(|a| ajuan::boleh_lihat(u, a))
            .map(|a| ajuan::baris(u, a))
            .collect::<Vec<_>>();
        let kontak = baris::<Kontak>(db, "SELECT data FROM setelan WHERE id=1", [])?
            .pop()
            .unwrap_or_default();
        let orang = auth::directory(db, false)?;
        Ok(Json(
            json!({"ajuan":daftar,"katalog":ajuan::katalog(),"orang":orang,"kontak":kontak}),
        ))
    })
    .await
}
pub async fn rincian(
    State(app): State<App>,
    Extension(s): Extension<Session>,
    Path(id): Path<i64>,
) -> Result<Json<Value>> {
    app.db(move |db| {
        let a = ambil(db, id)?;
        if !ajuan::boleh_lihat(&s.user, &a) {
            return Err(ABSENT);
        }
        let jejak = baris::<Value>(
            db,
            "SELECT data FROM ajuan_log WHERE ajuan=? ORDER BY id DESC LIMIT 200",
            [id],
        )?;
        Ok(Json(
            json!({"ajuan":ajuan::baris(&s.user, &a),"jejak":jejak}),
        ))
    })
    .await
}
pub async fn buat(
    State(app): State<App>,
    Extension(s): Extension<Session>,
    Json(b): Json<ajuan::Baru>,
) -> Result<Json<Value>> {
    app.write(s, move |db, u| buat_di_db(db, u, &b)).await
}
fn buat_di_db(db: &Connection, u: &User, b: &ajuan::Baru) -> Result<Json<Value>> {
    let id = db.query_row("SELECT coalesce(max(id),0)+1 FROM ajuan", [], |r| r.get(0))?;
    let a = ajuan::buat(db, u, b, id, waktu(db)?)?;
    db.execute(
        "INSERT INTO ajuan(id,data) VALUES(?,?)",
        params![id, serde_json::to_string(&a)?],
    )?;
    catat(db, u, &a, "Mengirim", "")
}
impl guru::Simpan for Connection {
    const AKUN: &'static str = "SELECT id,name AS nama FROM users";
    fn baca_guru(&self, sql: &str, args: &[String]) -> Result<Vec<Value>> {
        baris(self, sql, rusqlite::params_from_iter(args))
    }
    fn terbitkan(&self, u: &User, b: ajuan::Baru) -> Result<Value> {
        Ok(buat_di_db(self, u, &b)?.0)
    }
}
pub async fn guru(
    State(app): State<App>,
    Extension(s): Extension<Session>,
    Json(body): Json<Value>,
) -> Result<Json<Value>> {
    app.write(s, move |db, u| guru::proses(db, u, body).map(Json))
        .await
}
pub async fn ubah(
    State(app): State<App>,
    Extension(s): Extension<Session>,
    Path(id): Path<i64>,
    Json(b): Json<ajuan::Aksi>,
) -> Result<Json<Value>> {
    app.write(s, move |db, u| {
        let h = ajuan::ubah(db, u, &ambil(db, id)?, &b, waktu(db)?)?;
        db.execute(
            "UPDATE ajuan SET data=? WHERE id=?",
            params![serde_json::to_string(&h.ajuan)?, id],
        )?;
        catat(db, u, &h.ajuan, h.label, &h.catatan)
    })
    .await
}
pub async fn kontak(
    State(app): State<App>,
    Extension(s): Extension<Session>,
    Json(b): Json<Kontak>,
) -> Result<Json<Value>> {
    app.write(s, move |db, u| {
        let k = ajuan::kontak(u, &b)?;
        db.execute(
            "INSERT INTO setelan(id,data) VALUES(1,?) ON CONFLICT(id) DO UPDATE SET data=excluded.data",
            [serde_json::to_string(&k)?],
        )?;
        Ok(Json(json!(k)))
    })
    .await
}
