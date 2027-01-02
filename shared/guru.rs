//! Ruang guru memakai catatan final Ajuan. Draf hanya milik penulis dan tidak masuk log Ajuan.
use super::*;
use ajuan::{Ajuan, Isian};

const JENIS: [&str; 4] = ["jurnal", "perangkat", "hasil-ajar", "evaluasi-diri"];
const BATAS: usize = 30;

pub trait Simpan: rules::Lookup {
    // Ekspresi tetap dari adapter SQLite, tidak berasal dari masukan pengguna.
    const AKUN: &'static str;
    fn baca_guru(&self, sql: &str, args: &[String]) -> Result<Vec<Value>>;
    fn terbitkan(&self, u: &User, b: ajuan::Baru) -> Result<Value>;
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, tag = "aksi", rename_all = "snake_case")]
enum Perintah {
    Daftar {
        ruang: String,
        #[serde(default)]
        semua: bool,
        #[serde(default)]
        sebelum: u64,
        #[serde(default)]
        cari: String,
        #[serde(default)]
        bulan: String,
        #[serde(default)]
        tahap: String,
    },
    Simpan {
        id: u64,
        revisi: u64,
        jenis: String,
        isi: Isian,
        kirim: bool,
    },
    Hapus {
        id: u64,
        revisi: u64,
    },
}

fn katalog(ruang: &str) -> Result<Vec<Value>> {
    let jenis = match ruang {
        "jurnal" => &JENIS[..1],
        "buku" => &JENIS[1..],
        _ => return Err(bad("Ruang guru tidak ditemukan.")),
    };
    Ok(ajuan::katalog()
        .as_array()
        .into_iter()
        .flatten()
        .filter(|j| jenis.contains(&j["kunci"].as_str().unwrap_or("")))
        .cloned()
        .collect())
}

fn draf(db: &impl Simpan, u: &User) -> Result<Vec<Value>> {
    db.baca_guru("SELECT json_object('id',id,'jenis',jenis,'revisi',revisi,'isi',json(isi),'diubah',diubah) AS data
        FROM guru_draf WHERE pemilik=? ORDER BY diubah DESC,id DESC", &[u.id.to_string()])
}

struct Saringan {
    semua: bool,
    sebelum: u64,
    cari: String,
    bulan: String,
    tahap: String,
}
fn daftar<S: Simpan>(db: &S, u: &User, ruang: &str, s: Saringan) -> Result<Value> {
    let katalog = katalog(ruang)?;
    if s.cari.chars().count() > 80 || s.tahap.len() > 40 || s.sebelum > i64::MAX as u64 {
        return Err(bad("Periksa kembali penyaring."));
    }
    if !s.bulan.is_empty() {
        let format = time::macros::format_description!("[year]-[month]-[day]");
        if ruang != "jurnal"
            || s.bulan.len() != 7
            || time::Date::parse(&format!("{}-01", s.bulan), format).is_err()
        {
            return Err(bad("Bulan tidak valid."));
        }
    }
    let pengawas = u.manager() || u.head();
    if s.semua && !pengawas {
        return Err(FORBID);
    }
    let milik = u.id.to_string();
    let jenis = if ruang == "jurnal" {
        "json_extract(a.data,'$.jenis') = 'jurnal'"
    } else {
        "json_extract(a.data,'$.jenis') IN ('perangkat','hasil-ajar','evaluasi-diri')"
    };
    // Batasi pemilik sebelum paginasi. Jangan mengirim kontak atau direktori akun.
    let sql = format!("SELECT json_object('nama',p.nama,'ajuan',json(a.data)) AS data FROM ajuan a
        LEFT JOIN ({}) p ON p.id=json_extract(a.data,'$.pengaju')
        WHERE {jenis} AND (?1='1' OR json_extract(a.data,'$.pengaju')=CAST(?2 AS INTEGER))
        AND (?3='0' OR a.id<CAST(?3 AS INTEGER))
        AND (?4='' OR substr(json_extract(a.data,'$.isi.tanggal'),1,7)=?4)
        AND (?5='' OR json_extract(a.data,'$.tahap')=?5)
        AND (?6='' OR instr(lower(coalesce(p.nama,'') || ' ' || json_extract(a.data,'$.kode') || ' ' ||
            json_extract(a.data,'$.isi')),lower(?6))>0)
        ORDER BY a.id DESC LIMIT {}", S::AKUN, BATAS+1);
    let hasil = db.baca_guru(
        &sql,
        &[
            u8::from(s.semua).to_string(),
            milik,
            s.sebelum.to_string(),
            s.bulan,
            s.tahap,
            s.cari.trim().to_owned(),
        ],
    )?;
    let lanjut = hasil.len() > BATAS;
    let mut daftar = Vec::new();
    for mut v in hasil.into_iter().take(BATAS) {
        let a: Ajuan = serde_json::from_value(v["ajuan"].take())?;
        if !ajuan::boleh_lihat(u, &a) {
            return Err(FORBID);
        }
        let mut r = ajuan::baris(u, &a);
        r["nama"] = v["nama"].take();
        daftar.push(r);
    }
    let konsep: Vec<_> = draf(db, u)?
        .into_iter()
        .filter(|d| katalog.iter().any(|j| j["kunci"] == d["jenis"]))
        .collect();
    Ok(json!({"daftar":daftar,"lanjut":lanjut,"katalog":katalog,"draf":konsep,"pengawas":pengawas}))
}

// Semua operasi berikut dilakukan dalam transaksi sesi yang sama dengan penyimpanan Ajuan.
pub fn proses(db: &impl Simpan, u: &User, isi: Value) -> Result<Value> {
    if !u.active || u.must_change {
        return Err(FORBID);
    }
    let perintah = serde_json::from_value(isi)
        .map_err(|_| bad("Format permintaan ruang guru tidak valid."))?;
    let (id, revisi) = match &perintah {
        Perintah::Daftar { .. } => (0, 0),
        Perintah::Simpan { id, revisi, .. } | Perintah::Hapus { id, revisi } => (*id, *revisi),
    };
    let pemilik = u.id.to_string();
    let mut lama = Value::Null;
    if id != 0 {
        lama = db.baca_guru("SELECT json_object('jenis',jenis,'revisi',revisi) AS data FROM guru_draf WHERE pemilik=? AND id=?",
            &[pemilik.clone(),id.to_string()])?.pop().ok_or(ABSENT)?;
        if lama["revisi"] != revisi {
            return Err(CONFLICT);
        }
    } else if revisi != 0 {
        return Err(CONFLICT);
    }
    let hapus = || -> Result<()> {
        if id == 0 {
            return Err(ABSENT);
        }
        db.baca_guru(
            "DELETE FROM guru_draf WHERE pemilik=? AND id=? RETURNING json_object('id',id) AS data",
            &[pemilik.clone(), id.to_string()],
        )?
        .pop()
        .ok_or(ABSENT)?;
        Ok(())
    };
    match perintah {
        Perintah::Daftar {
            ruang,
            semua,
            sebelum,
            cari,
            bulan,
            tahap,
        } => daftar(
            db,
            u,
            &ruang,
            Saringan {
                semua,
                sebelum,
                cari,
                bulan,
                tahap,
            },
        ),
        Perintah::Hapus { .. } => {
            hapus()?;
            Ok(json!({}))
        }
        Perintah::Simpan {
            jenis, isi, kirim, ..
        } => {
            if !JENIS.contains(&jenis.as_str()) || (id != 0 && lama["jenis"] != jenis) {
                return Err(bad("Jenis dokumen tidak sesuai."));
            }
            if kirim {
                let hasil = db.terbitkan(u, ajuan::Baru { jenis, isi })?;
                if id != 0 {
                    hapus()?;
                }
                return Ok(hasil);
            }
            let (rapi, _) = ajuan::periksa(db, u, ajuan::jenis(&jenis)?, &isi, false)?;
            if rapi.is_empty() {
                return Err(bad("Isi sedikitnya satu kolom dahulu."));
            }
            let isi = serde_json::to_string(&rapi)?;
            let mut hasil = if id == 0 {
                db.baca_guru(
                    "INSERT INTO guru_draf(pemilik,jenis,isi) SELECT ?1,?2,?3
                    WHERE (SELECT count(*) FROM guru_draf WHERE pemilik=?1)<30
                    RETURNING json_object('id',id,'revisi',revisi) AS data",
                    &[pemilik, jenis, isi],
                )?
            } else {
                db.baca_guru("UPDATE guru_draf SET isi=?,revisi=revisi+1,diubah=unixepoch() WHERE pemilik=? AND id=?
                    RETURNING json_object('id',id,'revisi',revisi) AS data",&[isi,pemilik,id.to_string()])?
            };
            hasil
                .pop()
                .ok_or(bad("Ada 30 draf. Kirim atau hapus salah satunya dahulu."))
        }
    }
}
