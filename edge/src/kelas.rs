//! Penyimpanan akademik tetap di SQLite Durable Object yang sama dengan sesi.
use super::*;
use worker::SqlStorageValue;
fn nilai(args: &[String]) -> Vec<SqlStorageValue> {
    args.iter().cloned().map(Into::into).collect()
}
impl akademik::Simpan for Board {
    fn baca<T: serde::de::DeserializeOwned>(&self, sql: &str, args: &[String]) -> Result<Vec<T>> {
        self.rows(sql, nilai(args))
    }
    fn tulis(&self, sql: &str, args: &[String]) -> Result<()> {
        self.0.exec(sql, nilai(args))?;
        Ok(())
    }
    fn staf(&self) -> Result<Vec<User>> {
        self.rows("SELECT data FROM people ORDER BY id", vec![])
    }
}
