//! Adapter SQLite. Pembacaan juga lewat transaksi yang memeriksa ulang sesi.
use super::*;
impl akademik::Simpan for Connection {
    fn baca<T: serde::de::DeserializeOwned>(&self, sql: &str, args: &[String]) -> Result<Vec<T>> {
        self.prepare(sql)?
            .query_map(rusqlite::params_from_iter(args), |row| {
                row.get::<_, String>(0)
            })?
            .map(|r| serde_json::from_str(&r?).map_err(|_| bad("Data kelas tidak dapat dibaca.")))
            .collect()
    }
    fn tulis(&self, sql: &str, args: &[String]) -> Result<()> {
        self.execute(sql, rusqlite::params_from_iter(args))?;
        Ok(())
    }
    fn staf(&self) -> Result<Vec<User>> {
        auth::directory(self, true)?
            .into_iter()
            .map(|v| Ok(serde_json::from_value(v)?))
            .collect()
    }
}
pub async fn proses(
    State(app): State<App>,
    Extension(s): Extension<Session>,
    data: std::result::Result<Json<Value>, axum::extract::rejection::JsonRejection>,
) -> Result<Json<Value>> {
    let Json(body) = data.map_err(|_| bad("Permintaan tidak dapat dibaca."))?;
    app.write(s, move |db, u| akademik::proses(db, u, body).map(Json))
        .await
}
