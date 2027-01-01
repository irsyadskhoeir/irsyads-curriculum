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
pub async fn katalog(
    State(app): State<App>,
    Extension(s): Extension<Session>,
) -> Result<Json<Value>> {
    let drive = app.drive.clone();
    app.db(move |db| {
        let mut isi = pustaka::katalog(&akses(db)?, &s.user, |nama| drive.get(nama).cloned());
        if s.user.admin() {
            isi["orang"] = json!(auth::directory(db, false)?);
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
        .db(move |db| pustaka::baca(&akses(db)?, &s.user, &buku, |nama| drive.get(nama).cloned()))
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
        db.execute(
            "INSERT INTO pustaka(revisi,data,oleh,waktu) VALUES(?,?,?,unixepoch())",
            params![a.revisi, serde_json::to_string(&a)?, u.id],
        )?;
        Ok(Json(json!(a)))
    })
    .await
}
