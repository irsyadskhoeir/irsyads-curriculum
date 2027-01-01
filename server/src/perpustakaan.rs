//! Penyimpanan izin buku pada server lokal. Aturannya ada di `shared/pustaka.rs`.
use super::*;
use pustaka::Akses;

fn akses(db: &Connection) -> Result<Akses> {
    let data: Option<String> = db
        .query_row(
            "SELECT data FROM pustaka ORDER BY revisi DESC LIMIT 1",
            [],
            |r| r.get(0),
        )
        .optional()?;
    data.map_or_else(|| Ok(Akses::default()), |s| Ok(serde_json::from_str(&s)?))
}
fn pembaca(db: &Connection, s: &Session) -> Result<User> {
    let u = auth::find(db, &s.key)?.ok_or(UNAUTH)?.user;
    if u.id != s.user.id || u.must_change || u.revision != s.user.revision {
        return Err(FORBID);
    }
    Ok(u)
}
pub async fn katalog(
    State(app): State<App>,
    Extension(s): Extension<Session>,
) -> Result<Json<Value>> {
    let drive = app.drive.clone();
    app.db(move |db| {
        let tx = db.transaction()?;
        let u = pembaca(&tx, &s)?;
        let mut isi = pustaka::katalog(&akses(&tx)?, &u, |nama| drive.get(nama).cloned());
        if u.admin() {
            isi["orang"] = json!(auth::directory(&tx, false)?);
        }
        Ok(Json(isi))
    })
    .await
}
pub async fn baca(
    State(app): State<App>,
    Extension(s): Extension<Session>,
    Path(buku): Path<String>,
) -> Result<Response> {
    let drive = app.drive.clone();
    let tujuan = app
        .db(move |db| {
            let tx = db.transaction()?;
            let u = pembaca(&tx, &s)?;
            pustaka::baca(&akses(&tx)?, &u, &buku, |nama| drive.get(nama).cloned())
        })
        .await?;
    Ok((StatusCode::FOUND, [(header::LOCATION, tujuan)]).into_response())
}
pub async fn atur(
    State(app): State<App>,
    Extension(s): Extension<Session>,
    Json(b): Json<Akses>,
) -> Result<Json<Value>> {
    app.write(s, move |db, u| {
        let a = pustaka::atur(db, u, &akses(db)?, b)?;
        catat_akses(db, u, &a)?;
        Ok(Json(json!(a)))
    })
    .await
}
pub fn cabut_akses_buku(db: &Connection, admin: &User, id: i64) -> Result<()> {
    if let Some(a) = pustaka::cabut_akun(akses(db)?, id) {
        catat_akses(db, admin, &a)?;
    }
    Ok(())
}
fn catat_akses(db: &Connection, u: &User, a: &Akses) -> Result<()> {
    db.execute(
        "INSERT INTO pustaka(revisi,data,oleh,waktu) VALUES(?,?,?,unixepoch())",
        params![a.revisi, serde_json::to_string(a)?, u.id],
    )?;
    Ok(())
}
