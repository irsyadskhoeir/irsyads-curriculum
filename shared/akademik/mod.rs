//! Aturan akademik privat. Hanya dikompilasi pada kedua server.
//! Semua operasi dijalankan dalam satu transaksi dengan sesi yang sudah diperiksa.
use super::{ABSENT, CONFLICT, FORBID, Result, User, bad};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

mod catat;
mod lihat;

pub const SKEMA: &str = include_str!("schema.sql");

pub trait Simpan {
    fn baca<T: DeserializeOwned>(&self, sql: &str, args: &[String]) -> Result<Vec<T>>;
    fn tulis(&self, sql: &str, args: &[String]) -> Result<()>;
    fn staf(&self) -> Result<Vec<User>>;
}

#[derive(Serialize, Deserialize, Clone)]
struct Tugas {
    akun: i64,
    revisi: i64,
    // Kosong hanya untuk penugasan wali kelas.
    mapel: String,
}

#[derive(Serialize, Deserialize, PartialEq, Eq, Clone, Copy)]
enum Tahap {
    Draf,
    Diajukan,
    Revisi,
    Disahkan,
}

#[derive(Serialize, Deserialize)]
struct Kelas {
    id: u32,
    nama: String,
    tahun: i32,
    semester: u8,
    versi: u32,
    tahap: Tahap,
    mapel: Vec<String>,
    tugas: Vec<Tugas>,
    pesan: String,
}

#[derive(Serialize, Deserialize, Clone)]
#[serde(deny_unknown_fields)]
struct Murid {
    id: u32,
    kode: String,
    nama: String,
    aktif: bool,
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq)]
enum Hadir {
    H,
    S,
    I,
    A,
    T,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Presensi {
    id: u32,
    tanggal: String,
    mapel: String,
    jp: u8,
    sampai: u8,
    materi: String,
    #[serde(deserialize_with = "peserta")]
    status: BTreeMap<u32, Hadir>,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Soal {
    id: u32,
    mapel: String,
    topik: String,
    pertanyaan: String,
    kunci: String,
}

#[derive(Serialize, Deserialize)]
enum Jenis {
    Formatif,
    Sumatif,
    Praktik,
    Projek,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Asesmen {
    id: u32,
    mapel: String,
    judul: String,
    tanggal: String,
    jenis: Jenis,
    bobot: u8,
    soal: Vec<u32>,
    #[serde(deserialize_with = "peserta")]
    nilai: BTreeMap<u32, Option<u8>>,
}

// JSON menggunakan kunci teks, termasuk saat dibaca dari enum bertanda.
fn peserta<'de, D: serde::Deserializer<'de>, T: Deserialize<'de>>(
    de: D,
) -> std::result::Result<BTreeMap<u32, T>, D::Error> {
    BTreeMap::<String, T>::deserialize(de)?
        .into_iter()
        .map(|(kode, v)| {
            let id = kode
                .parse::<u32>()
                .ok()
                .filter(|n| *n != 0 && n.to_string() == kode)
                .ok_or_else(|| serde::de::Error::custom("ID peserta tidak valid"))?;
            Ok((id, v))
        })
        .collect()
}
#[derive(Serialize, Deserialize)]
struct Catatan {
    id: u32,
    teks: String,
}

#[derive(Deserialize, Copy, Clone, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
enum Bagian {
    Murid,
    Presensi,
    Asesmen,
    Rapor,
    Akses,
}

#[derive(Deserialize)]
#[serde(tag = "aksi", rename_all = "lowercase", deny_unknown_fields)]
enum Permintaan {
    Daftar {},
    Buat {
        nama: String,
        tahun: i32,
        semester: u8,
    },
    Buka {
        kelas: u32,
        bagian: Bagian,
    },
    Cek {
        kelas: u32,
        bagian: Bagian,
    },
    Simpan {
        kelas: u32,
        versi: u32,
        isi: Perubahan,
    },
}

#[derive(Deserialize)]
#[serde(
    tag = "jenis",
    content = "data",
    rename_all = "lowercase",
    deny_unknown_fields
)]
enum Perubahan {
    Mapel(String),
    Tugas {
        akun: i64,
        mapel: String,
        berikan: bool,
    },
    Murid(Murid),
    Presensi(Presensi),
    Soal(Soal),
    Asesmen(Asesmen),
    Catatan {
        id: u32,
        teks: String,
    },
    Ajukan,
    Revisi(String),
    Sahkan,
}

fn pengajar(u: &User) -> bool {
    u.active && !u.must_change && matches!(u.role.as_str(), "guru" | "koordinator")
}

impl Kelas {
    fn bertugas(&self, u: &User, mapel: &str) -> bool {
        pengajar(u)
            && self
                .tugas
                .iter()
                .any(|t| t.akun == u.id && t.revisi == u.revision && t.mapel == mapel)
    }
    fn wali(&self, u: &User) -> bool {
        self.bertugas(u, "")
    }
    fn ajar(&self, u: &User, mapel: &str) -> bool {
        self.mapel.iter().any(|m| m == mapel) && (u.manager() || self.bertugas(u, mapel))
    }
    fn boleh(&self, u: &User, bagian: Bagian) -> bool {
        if !u.active || u.must_change {
            return false;
        }
        if u.manager() {
            return true;
        }
        if u.head() {
            return bagian == Bagian::Rapor
                && matches!(self.tahap, Tahap::Diajukan | Tahap::Disahkan);
        }
        match bagian {
            Bagian::Akses => false,
            Bagian::Rapor => self.wali(u),
            Bagian::Murid | Bagian::Presensi | Bagian::Asesmen => {
                self.wali(u) || self.mapel.iter().any(|m| self.ajar(u, m))
            }
        }
    }
    fn terkunci(&self) -> bool {
        matches!(self.tahap, Tahap::Diajukan | Tahap::Disahkan)
    }
    fn ringkas(&self, u: &User) -> Value {
        let semua = u.manager() || self.wali(u) || u.head();
        let ajar: Vec<_> = self.mapel.iter().filter(|m| self.ajar(u, m)).collect();
        json!({"id":self.id,"nama":self.nama,"tahun":self.tahun,"semester":self.semester,"versi":self.versi,
            "tahap":self.tahap,"terkunci":self.terkunci(),"wali":self.wali(u),
            "mapel":if semua{self.mapel.iter().collect::<Vec<_>>()}else{ajar.clone()},
            "ajar":ajar,"rapor":self.boleh(u,Bagian::Rapor)})
    }
    fn simpan(&self, db: &impl Simpan, u: &User, aksi: &str) -> Result<Value> {
        db.tulis("INSERT INTO ak_kelas(id,data) VALUES(?,?) ON CONFLICT(id) DO UPDATE SET data=excluded.data",
            &[self.id.to_string(),serde_json::to_string(self)?])?;
        db.tulis(
            "INSERT INTO ak_jejak(kelas,versi,aktor,tindakan) VALUES(?,?,?,?)",
            &[
                self.id.to_string(),
                self.versi.to_string(),
                u.id.to_string(),
                aksi.into(),
            ],
        )?;
        Ok(json!({"id":self.id,"versi":self.versi}))
    }
    fn baca<T: DeserializeOwned>(&self, db: &impl Simpan, jenis: &str) -> Result<Vec<T>> {
        db.baca(
            "SELECT data FROM ak_baris WHERE kelas=? AND jenis=? ORDER BY id",
            &[self.id.to_string(), jenis.into()],
        )
    }
    fn tulis(&self, db: &impl Simpan, jenis: &str, id: u32, data: &impl Serialize) -> Result<()> {
        db.tulis("INSERT INTO ak_baris(kelas,jenis,id,data) VALUES(?,?,?,?) ON CONFLICT(kelas,jenis,id) DO UPDATE SET data=excluded.data",
            &[self.id.to_string(),jenis.into(),id.to_string(),serde_json::to_string(data)?])
    }
}

fn teks(v: &str, batas: usize, wajib: bool) -> Result<()> {
    if v.trim() != v
        || (wajib && v.is_empty())
        || v.chars().count() > batas
        || v.chars().any(|c| c.is_control() && c != '\n')
    {
        return Err(bad("Periksa panjang teks dan spasi di awal atau akhir."));
    }
    Ok(())
}

fn satu_baris(v: &str, batas: usize) -> Result<()> {
    teks(v, batas, true)?;
    if v.contains('\n') {
        return Err(bad("Gunakan satu baris teks."));
    }
    Ok(())
}

fn ambil(db: &impl Simpan, id: u32) -> Result<Kelas> {
    db.baca("SELECT data FROM ak_kelas WHERE id=?", &[id.to_string()])?
        .pop()
        .ok_or(ABSENT)
}
pub fn proses(db: &impl Simpan, u: &User, body: Value) -> Result<Value> {
    if !u.active || u.must_change {
        return Err(FORBID);
    }
    let perintah: Permintaan =
        serde_json::from_value(body).map_err(|_| bad("Format isian akademik tidak sesuai."))?;
    match perintah {
        Permintaan::Daftar {} => {
            let semua = db.baca::<Kelas>("SELECT data FROM ak_kelas ORDER BY id DESC", &[])?;
            let kelas = semua
                .iter()
                .filter(|k| k.boleh(u, Bagian::Murid) || k.boleh(u, Bagian::Rapor))
                .map(|k| k.ringkas(u))
                .collect::<Vec<_>>();
            Ok(json!({"kelas":kelas,"kelola":u.manager(),"kepala":u.head()}))
        }
        Permintaan::Buat {
            nama,
            tahun,
            semester,
        } => {
            if !u.manager() {
                return Err(FORBID);
            }
            satu_baris(&nama, 32)?;
            if !(2000..=2100).contains(&tahun) || !(1..=2).contains(&semester) {
                return Err(bad("Periksa tahun dan semester."));
            }
            let semua = db.baca::<Kelas>("SELECT data FROM ak_kelas ORDER BY id", &[])?;
            if semua.iter().any(|k| {
                k.nama.eq_ignore_ascii_case(&nama) && k.semester == semester && k.tahun == tahun
            }) {
                return Err(CONFLICT);
            }
            Kelas {
                id: semua.last().map_or(1, |k| k.id + 1),
                nama,
                tahun,
                semester,
                versi: 1,
                tahap: Tahap::Draf,
                mapel: vec![],
                tugas: vec![],
                pesan: String::new(),
            }
            .simpan(db, u, "Membuat kelas")
        }
        Permintaan::Cek { kelas, bagian } => {
            let k = ambil(db, kelas)?;
            if !k.boleh(u, bagian) {
                return Err(ABSENT);
            }
            Ok(k.ringkas(u))
        }
        Permintaan::Buka { kelas, bagian } => {
            let k = ambil(db, kelas)?;
            if !k.boleh(u, bagian) {
                return Err(ABSENT);
            }
            k.lihat(db, u, bagian)
        }
        Permintaan::Simpan { kelas, versi, isi } => {
            let mut k = ambil(db, kelas)?;
            if !k.boleh(u, Bagian::Murid) && !k.boleh(u, Bagian::Rapor) {
                return Err(ABSENT);
            }
            if k.versi != versi {
                return Err(CONFLICT);
            }
            let label = k.ubah(db, u, isi)?;
            k.versi += 1;
            k.simpan(db, u, label)
        }
    }
}
