//! Penyimpanan izin buku di Durable Object. Aturannya ada di `shared/pustaka.rs`.
use super::*;
use pustaka::Akses;

impl Board {
    fn akses(&self) -> Result<Akses> {
        Ok(self
            .rows(
                "SELECT data FROM pustaka ORDER BY revisi DESC LIMIT 1",
                vec![],
            )?
            .pop()
            .unwrap_or_default())
    }
    pub fn katalog_buku(&self, u: &User, env: &Env) -> Result<Value> {
        let mut isi = pustaka::katalog(&self.akses()?, u, |nama| rahasia(env, nama));
        if u.admin() {
            isi["orang"] = json!(self.orang()?);
        }
        Ok(isi)
    }
    /// Mengarahkan ke penampil resmi. Isi buku tidak melewati Worker.
    pub fn baca_buku(&self, u: &User, buku: &str, env: &Env) -> Result<Response> {
        let tujuan = pustaka::baca(&self.akses()?, u, buku, |nama| rahasia(env, nama))?;
        let mut r = Response::empty()?.with_status(302);
        r.headers_mut().set("Location", &tujuan)?;
        Ok(r)
    }
    pub fn atur_buku(&self, u: &User, body: Value) -> Result<Value> {
        let a = pustaka::atur(self, u, &self.akses()?, serde_json::from_value(body)?)?;
        self.catat_akses(u, &a)?;
        Ok(json!(a))
    }
    pub fn cabut_akses_buku(&self, admin: &User, id: i64) -> Result<()> {
        if let Some(a) = pustaka::cabut_akun(self.akses()?, id) {
            self.catat_akses(admin, &a)?;
        }
        Ok(())
    }
    fn catat_akses(&self, u: &User, a: &Akses) -> Result<()> {
        self.0.exec(
            "INSERT INTO pustaka(revisi,data,oleh,waktu) VALUES(?,?,?,unixepoch())",
            vec![
                a.revisi.into(),
                serde_json::to_string(a)?.into(),
                u.id.into(),
            ],
        )?;
        Ok(())
    }
}
fn rahasia(env: &Env, nama: &str) -> Option<String> {
    env.secret(nama).ok().map(|s| s.to_string())
}
