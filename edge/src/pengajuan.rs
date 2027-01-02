//! Penyimpanan ajuan di Durable Object. Aturannya ada di `shared/ajuan.rs`.
use super::*;
use ajuan::{Ajuan, Kontak};

impl guru::Simpan for Board {
    const AKUN: &'static str = "SELECT id,json_extract(data,'$.name') AS nama FROM people";
    fn baca_guru(&self, sql: &str, args: &[String]) -> Result<Vec<Value>> {
        self.rows(sql, args.iter().cloned().map(Into::into).collect())
    }
    fn terbitkan(&self, u: &User, b: ajuan::Baru) -> Result<Value> {
        self.buat_ajuan(u, json!({"jenis":b.jenis,"isi":b.isi}))
    }
}

impl Board {
    fn waktu(&self) -> Result<i64> {
        self.number("SELECT unixepoch() AS n", vec![])
    }
    /// Nama dan peran tanpa nama pengguna.
    pub fn orang(&self) -> Result<Vec<Value>> {
        self.rows(
            "SELECT json_object('id',id,'name',json_extract(data,'$.name'),'role',json_extract(data,'$.role'),'active',json(CASE json_extract(data,'$.active') WHEN 1 THEN 'true' ELSE 'false' END)) AS data FROM people ORDER BY json_extract(data,'$.name')",
            vec![],
        )
    }
    pub fn daftar_ajuan(&self, u: &User) -> Result<Value> {
        let daftar = self
            .rows::<Ajuan>("SELECT data FROM ajuan ORDER BY id DESC LIMIT 1000", vec![])?
            .iter()
            .filter(|a| ajuan::boleh_lihat(u, a))
            .map(|a| ajuan::baris(u, a))
            .collect::<Vec<_>>();
        let orang = self.orang()?;
        let kontak = self
            .rows::<Kontak>("SELECT data FROM setelan WHERE id=1", vec![])?
            .pop()
            .unwrap_or_default();
        Ok(json!({"ajuan":daftar,"katalog":ajuan::katalog(),"orang":orang,"kontak":kontak}))
    }
    fn ajuan(&self, id: i64) -> Result<Ajuan> {
        self.rows("SELECT data FROM ajuan WHERE id=?", vec![id.into()])?
            .pop()
            .ok_or(ABSENT)
    }
    pub fn rincian_ajuan(&self, u: &User, id: i64) -> Result<Value> {
        let a = self.ajuan(id)?;
        if !ajuan::boleh_lihat(u, &a) {
            return Err(ABSENT);
        }
        let jejak = self.rows::<Value>(
            "SELECT data FROM ajuan_log WHERE ajuan=? ORDER BY id DESC LIMIT 200",
            vec![id.into()],
        )?;
        Ok(json!({"ajuan":ajuan::baris(u, &a),"jejak":jejak}))
    }
    fn catat_ajuan(&self, u: &User, a: &Ajuan, label: &str, catatan: &str) -> Result<Value> {
        let id = self.number("SELECT coalesce(max(id),0)+1 AS n FROM ajuan_log", vec![])?;
        let data = ajuan::peristiwa(u, a, label, catatan, self.waktu()?);
        self.0.exec(
            "INSERT INTO ajuan_log(id,ajuan,data) VALUES(?,?,?)",
            vec![id.into(), a.id.into(), data.to_string().into()],
        )?;
        Ok(ajuan::baris(u, a))
    }
    pub fn buat_ajuan(&self, u: &User, body: Value) -> Result<Value> {
        let id = self.number("SELECT coalesce(max(id),0)+1 AS n FROM ajuan", vec![])?;
        let a = ajuan::buat(self, u, &serde_json::from_value(body)?, id, self.waktu()?)?;
        self.0.exec(
            "INSERT INTO ajuan(id,data) VALUES(?,?)",
            vec![id.into(), serde_json::to_string(&a)?.into()],
        )?;
        self.catat_ajuan(u, &a, "Mengirim", "")
    }
    pub fn ubah_ajuan(&self, u: &User, id: i64, body: Value) -> Result<Value> {
        let lama = self.ajuan(id)?;
        let h = ajuan::ubah(
            self,
            u,
            &lama,
            &serde_json::from_value(body)?,
            self.waktu()?,
        )?;
        self.0.exec(
            "UPDATE ajuan SET data=? WHERE id=?",
            vec![serde_json::to_string(&h.ajuan)?.into(), id.into()],
        )?;
        self.catat_ajuan(u, &h.ajuan, h.label, &h.catatan)
    }
    pub fn ubah_kontak(&self, u: &User, body: Value) -> Result<Value> {
        let k = ajuan::kontak(u, &serde_json::from_value(body)?)?;
        self.0.exec(
            "INSERT INTO setelan(id,data) VALUES(1,?) ON CONFLICT(id) DO UPDATE SET data=excluded.data",
            vec![serde_json::to_string(&k)?.into()],
        )?;
        Ok(json!(k))
    }
}
