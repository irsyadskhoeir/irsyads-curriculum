//! Peran yang diakui oleh server lokal dan Worker. Nama akun tidak pernah menentukan wewenang.
use super::*;

#[derive(Serialize, Deserialize, Clone)]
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
