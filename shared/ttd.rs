//! Aturan murni tanda tangan elektronik internal madrasah.
//! Tanpa ketergantungan `worker`; dapat diuji langsung di server dan dipakai di Worker.
use super::*;
use sha2::{Digest, Sha256};

pub const MAX_PDF_BYTES: usize = 5 * 1024 * 1024;
pub const MAX_PENANDA: usize = 6;
pub const MAX_GARIS: usize = 40;
pub const MAX_TITIK: usize = 1500;
pub const MAX_GORESAN_JSON: usize = 24 * 1024;
pub const MAX_KOORD: u16 = 1000;

pub const JENIS_TTD: &[&str] = &["surat", "sk", "berita-acara", "laporan", "lainnya"];

pub trait TtdLookup {
    fn active_user(&self, id: i64) -> Result<Option<User>>;
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Letak {
    pub halaman: u32,
    pub x: f64,
    pub y: f64,
    pub lebar: f64,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Goresan {
    #[serde(default)]
    pub garis: Vec<Vec<[u16; 2]>>,
    #[serde(default)]
    pub teks: String,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Penanda {
    pub urutan: usize,
    pub user_id: i64,
    pub nama: String,
    pub jabatan: String,
    pub status: String,
    pub waktu: Option<i64>,
    pub letak: Option<Letak>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub goresan: Option<Goresan>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub alasan: String,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct BerkasPdf {
    pub sha256: String,
    pub ukuran: usize,
    pub halaman: u32,
    pub kunci_r2: String,
    pub diunggah: i64,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct DokumenTtd {
    pub id: i64,
    pub kode: String,
    pub cek: String,
    pub judul: String,
    pub jenis: String,
    pub rujukan: String,
    pub tahap: String,
    pub pembuat: i64,
    pub pembuat_nama: String,
    pub dibuat: i64,
    pub diubah: i64,
    pub revisi: i64,
    pub giliran: Option<usize>,
    pub penanda: Vec<Penanda>,
    pub asal: Option<BerkasPdf>,
    pub akhir: Option<BerkasPdf>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub alasan: String,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct LogTtd {
    pub id: i64,
    pub ttd: i64,
    pub waktu: i64,
    pub aktor_id: i64,
    pub aktor_nama: String,
    pub aktor_peran: String,
    pub aksi: String,
    pub catatan: String,
    pub revisi: i64,
    pub sha256: String,
    pub prev_hash: String,
    pub hash: String,
}

#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct PenandaInput {
    pub user_id: i64,
    pub jabatan: String,
}

#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct BuatTtd {
    pub judul: String,
    pub jenis: String,
    #[serde(default)]
    pub rujukan: String,
    pub penanda: Vec<PenandaInput>,
}

#[derive(Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct AksiTtd {
    pub aksi: String,
    pub revision: i64,
    pub sha256: Option<String>,
    pub password: Option<String>,
    pub setuju: Option<bool>,
    pub goresan: Option<Goresan>,
    pub letak: Option<Letak>,
    pub alasan: Option<String>,
}

pub struct HasilAksi {
    pub label: &'static str,
    pub catatan: String,
    pub perlu_cap: bool,
}

fn bersih(s: &str, min: usize, max: usize, pesan: &'static str) -> Result<String> {
    let t = s.trim();
    let len = t.chars().count();
    if len < min || len > max || t.chars().any(char::is_control) {
        return Err(bad(pesan));
    }
    Ok(t.to_owned())
}

pub fn boleh_lihat(u: &User, doc: &DokumenTtd) -> bool {
    u.manager() || u.head() || doc.pembuat == u.id || doc.penanda.iter().any(|p| p.user_id == u.id)
}

pub fn kode_cek_sah(k: &str) -> bool {
    k.len() == 32 && k.bytes().all(|b| b.is_ascii_hexdigit())
}

pub fn validasi_goresan(g: &Goresan) -> Result<Goresan> {
    let json_bytes = serde_json::to_vec(g)?;
    if json_bytes.len() > MAX_GORESAN_JSON {
        return Err(bad("Data goresan melebihi batas 24 KB."));
    }
    let teks = g.teks.trim();
    if teks.chars().count() > 90 || teks.chars().any(char::is_control) {
        return Err(bad("Teks tanda tangan tidak valid atau terlalu panjang."));
    }
    if g.garis.is_empty() {
        if teks.chars().count() < 2 {
            return Err(bad("Isi goresan atau ketik nama minimal 2 karakter."));
        }
        return Ok(Goresan {
            garis: Vec::new(),
            teks: teks.to_owned(),
        });
    }
    if g.garis.len() > MAX_GARIS {
        return Err(bad("Jumlah garis melebihi batas 40 garis."));
    }
    let mut total_titik: usize = 0;
    for garis in &g.garis {
        if garis.is_empty() {
            return Err(bad("Terdapat garis kosong pada goresan."));
        }
        total_titik = total_titik.saturating_add(garis.len());
        if total_titik > MAX_TITIK {
            return Err(bad("Jumlah titik goresan melebihi batas 1.500 titik."));
        }
        for &[x, y] in garis {
            if x > MAX_KOORD || y > MAX_KOORD {
                return Err(bad("Koordinat titik harus antara 0 dan 1000."));
            }
        }
    }
    if total_titik < 2 {
        return Err(bad("Goresan tanda tangan terlalu singkat."));
    }
    Ok(Goresan {
        garis: g.garis.clone(),
        teks: teks.to_owned(),
    })
}

/// Dua tanda tangan pada halaman yang sama tidak boleh saling menimpa.
/// Tinggi cap paling besar sekitar 17% dari tinggi halaman mendatar.
pub fn bertumpuk(a: &Letak, b: &Letak) -> bool {
    a.halaman > 0
        && a.halaman == b.halaman
        && a.x + 0.000_1 < b.x + b.lebar
        && b.x + 0.000_1 < a.x + a.lebar
        && (a.y - b.y).abs() < 0.17
}

pub fn validasi_letak(letak: &Letak, jumlah_halaman: u32) -> Result<Letak> {
    if !letak.x.is_finite() || !letak.y.is_finite() || !letak.lebar.is_finite() {
        return Err(bad("Koordinat letak tanda tangan tidak valid."));
    }
    if letak.halaman == 0 {
        if !(0.0..=1.0).contains(&letak.x)
            || !(0.0..=1.0).contains(&letak.y)
            || !(0.0..=1.0).contains(&letak.lebar)
        {
            return Err(bad("Nilai letak harus di antara 0 dan 1."));
        }
        return Ok(letak.clone());
    }
    if letak.halaman > jumlah_halaman {
        return Err(bad("Nomor halaman melebihi jumlah halaman dokumen."));
    }
    if !(0.0..1.0).contains(&letak.x)
        || !(0.0..=0.95).contains(&letak.y)
        || !(0.05..=0.9).contains(&letak.lebar)
        || letak.x + letak.lebar > 1.000_001
    {
        return Err(bad("Letak tanda tangan berada di luar batas halaman."));
    }
    Ok(letak.clone())
}

pub fn buat_dokumen(
    db: &impl TtdLookup,
    u: &User,
    id: i64,
    kode: String,
    cek: String,
    input: BuatTtd,
    waktu: i64,
) -> Result<DokumenTtd> {
    let judul = bersih(&input.judul, 3, 160, "Judul dokumen harus 3–160 huruf.")?;
    let jenis = input.jenis.trim().to_ascii_lowercase();
    if !JENIS_TTD.contains(&jenis.as_str()) {
        return Err(bad("Jenis dokumen tidak dikenal."));
    }
    let rujukan = bersih(
        &input.rujukan,
        0,
        40,
        "Rujukan maksimal 40 huruf tanpa karakter kontrol.",
    )?;
    if input.penanda.is_empty() || input.penanda.len() > MAX_PENANDA {
        return Err(bad("Tentukan 1 sampai 6 penanda tangan."));
    }
    let mut dipakai: Vec<i64> = Vec::with_capacity(input.penanda.len());
    let mut penanda: Vec<Penanda> = Vec::with_capacity(input.penanda.len());
    for (idx, p) in input.penanda.into_iter().enumerate() {
        if dipakai.contains(&p.user_id) {
            return Err(bad(
                "Satu akun hanya boleh menjadi penanda tangan satu kali.",
            ));
        }
        let jabatan = bersih(
            &p.jabatan,
            2,
            80,
            "Sebutan jabatan penanda harus 2–80 huruf.",
        )?;
        let akun = db
            .active_user(p.user_id)?
            .ok_or(bad("Akun penanda tangan tidak ditemukan atau nonaktif."))?;
        dipakai.push(p.user_id);
        penanda.push(Penanda {
            urutan: idx + 1,
            user_id: akun.id,
            nama: akun.name,
            jabatan,
            status: "Menunggu".into(),
            waktu: None,
            letak: None,
            goresan: None,
            alasan: String::new(),
        });
    }
    Ok(DokumenTtd {
        id,
        kode,
        cek,
        judul,
        jenis,
        rujukan,
        tahap: "Draf".into(),
        pembuat: u.id,
        pembuat_nama: u.name.clone(),
        dibuat: waktu,
        diubah: waktu,
        revisi: 1,
        giliran: None,
        penanda,
        asal: None,
        akhir: None,
        alasan: String::new(),
    })
}

/// Goresan hanya disimpan selama dokumen masih menunggu tanda tangan berikutnya.
pub fn hapus_goresan(doc: &mut DokumenTtd) {
    for p in &mut doc.penanda {
        p.goresan = None;
    }
}

pub fn terapkan_aksi(
    db: &impl TtdLookup,
    u: &User,
    doc: &mut DokumenTtd,
    req: AksiTtd,
    waktu: i64,
) -> Result<HasilAksi> {
    if req.revision != doc.revisi {
        return Err(CONFLICT);
    }
    match req.aksi.as_str() {
        "kirim" => {
            if doc.pembuat != u.id {
                return Err(FORBID);
            }
            if doc.tahap != "Draf" {
                return Err(bad("Hanya dokumen berstatus draf yang dapat dikirim."));
            }
            if doc.asal.is_none() {
                return Err(bad("Unggah berkas PDF terlebih dahulu sebelum mengirim."));
            }
            for p in &doc.penanda {
                if db.active_user(p.user_id)?.is_none() {
                    return Err(bad("Salah satu akun penanda tangan sudah nonaktif."));
                }
            }
            doc.tahap = "Menunggu".into();
            doc.giliran = Some(0);
            doc.revisi += 1;
            doc.diubah = waktu;
            Ok(HasilAksi {
                label: "Mengirim dokumen untuk ditandatangani",
                catatan: String::new(),
                perlu_cap: false,
            })
        }
        "tanda" => {
            if doc.tahap != "Menunggu" {
                return Err(bad("Dokumen tidak sedang menunggu tanda tangan."));
            }
            let idx = doc
                .giliran
                .ok_or(bad("Giliran tanda tangan tidak valid."))?;
            let already_signed = doc
                .penanda
                .iter()
                .any(|p| p.user_id == u.id && p.status == "Ditandatangani");
            if already_signed {
                return Err(bad("Anda sudah menandatangani dokumen ini."));
            }
            let penanda = doc
                .penanda
                .get(idx)
                .ok_or(bad("Giliran tanda tangan tidak valid."))?;
            if penanda.user_id != u.id {
                return Err(FORBID);
            }
            if req.setuju != Some(true) {
                return Err(bad("Centang persetujuan tanda tangan elektronik internal."));
            }
            if req.password.as_deref().unwrap_or_default().is_empty() {
                return Err(bad("Masukkan kata sandi akun untuk konfirmasi."));
            }
            let asal = doc
                .asal
                .as_ref()
                .ok_or(bad("Berkas dokumen asal belum tersedia."))?;
            let req_hash = req.sha256.as_deref().unwrap_or_default().trim();
            if !req_hash.eq_ignore_ascii_case(&asal.sha256) {
                return Err(bad(
                    "Hash SHA-256 dokumen tidak cocok dengan berkas yang dibuka.",
                ));
            }
            let goresan = validasi_goresan(
                req.goresan
                    .as_ref()
                    .ok_or(bad("Goresan tanda tangan belum diisi."))?,
            )?;
            let letak = validasi_letak(
                req.letak
                    .as_ref()
                    .ok_or(bad("Letak tanda tangan belum ditentukan."))?,
                asal.halaman,
            )?;
            if doc
                .penanda
                .iter()
                .filter_map(|p| p.letak.as_ref())
                .any(|l| bertumpuk(l, &letak))
            {
                return Err(bad(
                    "Posisi itu sudah dipakai penanda lain. Pilih posisi atau halaman lain.",
                ));
            }
            if let Some(p) = doc.penanda.get_mut(idx) {
                p.status = "Ditandatangani".into();
                p.waktu = Some(waktu);
                p.letak = Some(letak);
                p.goresan = Some(goresan);
            }
            let terakhir = idx + 1 >= doc.penanda.len();
            if terakhir {
                doc.giliran = None;
                doc.tahap = "Selesai".into();
            } else {
                doc.giliran = Some(idx + 1);
            }
            doc.revisi += 1;
            doc.diubah = waktu;
            Ok(HasilAksi {
                label: if terakhir {
                    "Menandatangani dan mengesahkan dokumen"
                } else {
                    "Menandatangani dokumen"
                },
                catatan: String::new(),
                perlu_cap: terakhir,
            })
        }
        "tolak" => {
            if doc.tahap != "Menunggu" {
                return Err(bad("Dokumen tidak sedang menunggu tanda tangan."));
            }
            let idx = doc
                .giliran
                .ok_or(bad("Giliran tanda tangan tidak valid."))?;
            let penanda = doc
                .penanda
                .get(idx)
                .ok_or(bad("Giliran tanda tangan tidak valid."))?;
            if penanda.user_id != u.id {
                return Err(FORBID);
            }
            let alasan = bersih(
                req.alasan.as_deref().unwrap_or_default(),
                3,
                500,
                "Alasan penolakan wajib diisi (3–500 huruf).",
            )?;
            if let Some(p) = doc.penanda.get_mut(idx) {
                p.status = "Ditolak".into();
                p.waktu = Some(waktu);
                p.alasan.clone_from(&alasan);
            }
            hapus_goresan(doc);
            doc.tahap = "Ditolak".into();
            doc.giliran = None;
            doc.alasan.clone_from(&alasan);
            doc.revisi += 1;
            doc.diubah = waktu;
            Ok(HasilAksi {
                label: "Menolak dokumen",
                catatan: alasan,
                perlu_cap: false,
            })
        }
        "batal" => {
            if doc.pembuat != u.id {
                return Err(FORBID);
            }
            if !matches!(doc.tahap.as_str(), "Draf" | "Menunggu") {
                return Err(bad(
                    "Dokumen yang sudah selesai atau berakhir tidak dapat dibatalkan.",
                ));
            }
            let alasan = bersih(
                req.alasan.as_deref().unwrap_or_default(),
                0,
                500,
                "Alasan pembatalan maksimal 500 huruf.",
            )?;
            hapus_goresan(doc);
            doc.tahap = "Dibatalkan".into();
            doc.giliran = None;
            doc.alasan.clone_from(&alasan);
            doc.revisi += 1;
            doc.diubah = waktu;
            Ok(HasilAksi {
                label: "Membatalkan dokumen",
                catatan: alasan,
                perlu_cap: false,
            })
        }
        _ => Err(bad("Aksi tidak dikenal.")),
    }
}

pub fn hash_awal_log() -> String {
    "0".repeat(64)
}

fn hitung_hash_log(log: &LogTtd) -> String {
    let bahan = json!({
        "id": log.id,
        "ttd": log.ttd,
        "waktu": log.waktu,
        "aktor_id": log.aktor_id,
        "aktor_nama": log.aktor_nama,
        "aktor_peran": log.aktor_peran,
        "aksi": log.aksi,
        "catatan": log.catatan,
        "revisi": log.revisi,
        "sha256": log.sha256,
        "prev_hash": log.prev_hash,
    });
    hex::encode(Sha256::digest(bahan.to_string().as_bytes()))
}

#[allow(clippy::too_many_arguments)]
pub fn buat_log(
    id: i64,
    ttd: i64,
    waktu: i64,
    u: &User,
    aksi: &str,
    catatan: &str,
    revisi: i64,
    sha256: &str,
    prev_hash: String,
) -> LogTtd {
    let mut log = LogTtd {
        id,
        ttd,
        waktu,
        aktor_id: u.id,
        aktor_nama: u.name.clone(),
        aktor_peran: u.role.clone(),
        aksi: aksi.to_owned(),
        catatan: catatan.to_owned(),
        revisi,
        sha256: sha256.to_owned(),
        prev_hash,
        hash: String::new(),
    };
    log.hash = hitung_hash_log(&log);
    log
}

pub fn verifikasi_rantai_log(logs: &[LogTtd]) -> bool {
    let mut prev = hash_awal_log();
    for log in logs {
        if log.prev_hash != prev {
            return false;
        }
        if hitung_hash_log(log) != log.hash {
            return false;
        }
        prev.clone_from(&log.hash);
    }
    true
}

fn giliran_saya(doc: &DokumenTtd, u: &User) -> bool {
    doc.tahap == "Menunggu"
        && doc
            .giliran
            .and_then(|i| doc.penanda.get(i))
            .is_some_and(|p| p.user_id == u.id)
}

fn penanda_publik_internal(p: &Penanda) -> Value {
    json!({
        "urutan": p.urutan,
        "user_id": p.user_id,
        "nama": p.nama,
        "jabatan": p.jabatan,
        "status": p.status,
        "waktu": p.waktu,
        "letak": p.letak,
        "alasan": p.alasan,
    })
}

fn berkas_ringkas(b: &BerkasPdf) -> Value {
    json!({
        "sha256": b.sha256,
        "ukuran": b.ukuran,
        "halaman": b.halaman,
        "diunggah": b.diunggah,
    })
}

pub fn ringkas_untuk(doc: &DokumenTtd, u: &User) -> Value {
    json!({
        "id": doc.id,
        "kode": doc.kode,
        "cek": doc.cek,
        "judul": doc.judul,
        "jenis": doc.jenis,
        "rujukan": doc.rujukan,
        "tahap": doc.tahap,
        "pembuat": doc.pembuat,
        "pembuat_nama": doc.pembuat_nama,
        "dibuat": doc.dibuat,
        "diubah": doc.diubah,
        "revisi": doc.revisi,
        "giliran": doc.giliran,
        "giliran_saya": giliran_saya(doc, u),
        "boleh_kirim": doc.tahap == "Draf" && doc.pembuat == u.id && doc.asal.is_some(),
        "boleh_batal": matches!(doc.tahap.as_str(), "Draf" | "Menunggu") && doc.pembuat == u.id,
        "ada_asal": doc.asal.is_some(),
        "ada_akhir": doc.akhir.is_some(),
        "penanda": doc.penanda.iter().map(penanda_publik_internal).collect::<Vec<_>>(),
    })
}

pub fn detail_untuk(doc: &DokumenTtd, logs: &[LogTtd], u: &User) -> Value {
    json!({
        "id": doc.id,
        "kode": doc.kode,
        "cek": doc.cek,
        "judul": doc.judul,
        "jenis": doc.jenis,
        "rujukan": doc.rujukan,
        "tahap": doc.tahap,
        "pembuat": doc.pembuat,
        "pembuat_nama": doc.pembuat_nama,
        "dibuat": doc.dibuat,
        "diubah": doc.diubah,
        "revisi": doc.revisi,
        "giliran": doc.giliran,
        "alasan": doc.alasan,
        "giliran_saya": giliran_saya(doc, u),
        "boleh_unggah": doc.tahap == "Draf" && doc.pembuat == u.id,
        "boleh_kirim": doc.tahap == "Draf" && doc.pembuat == u.id && doc.asal.is_some(),
        "boleh_batal": matches!(doc.tahap.as_str(), "Draf" | "Menunggu") && doc.pembuat == u.id,
        "asal": doc.asal.as_ref().map(berkas_ringkas),
        "akhir": doc.akhir.as_ref().map(berkas_ringkas),
        "penanda": doc.penanda.iter().map(penanda_publik_internal).collect::<Vec<_>>(),
        "jejak": logs,
        "jejak_utuh": verifikasi_rantai_log(logs),
    })
}

/// Jabatan diketik bebas dan dapat memuat nama orang. Halaman periksa hanya memakai label umum ini.
pub fn jabatan_umum(jabatan: &str) -> &'static str {
    let j = jabatan.to_lowercase();
    [
        (
            &["wakil kepala", "wakakur", "waka "][..],
            "Wakil Kepala Madrasah",
        ),
        (
            &["kepala madrasah", "kepala sekolah", "kamad"],
            "Kepala Madrasah",
        ),
        (&["tata usaha"], "Tata Usaha"),
        (
            &["kepala laboratorium", "kepala lab"],
            "Kepala Laboratorium",
        ),
        (&["koordinator"], "Koordinator"),
        (&["wali kelas"], "Wali Kelas"),
        (&["bendahara"], "Bendahara"),
        (&["sekretaris"], "Sekretaris"),
        (&["ketua"], "Ketua"),
        (&["komite"], "Komite Madrasah"),
        (&["pengawas"], "Pengawas"),
        (&["guru"], "Guru"),
    ]
    .into_iter()
    .find(|(kata, _)| kata.iter().any(|k| j.contains(k)))
    .map_or("Penanda tangan", |(_, label)| label)
}

/// Jawaban publik tanpa sesi untuk `/kurikulum/cek/?k=<kode>`.
/// Hanya memuat kode dokumen, status, SHA-256 asal dan akhir, serta jabatan dan waktu tanda tangan.
pub fn tampilan_cek(doc: &DokumenTtd) -> Value {
    json!({
        "kode": doc.kode,
        "status": doc.tahap,
        "sha256_asal": doc.asal.as_ref().map(|b| &b.sha256),
        "sha256_akhir": doc.akhir.as_ref().map(|b| &b.sha256),
        "penanda": doc.penanda.iter().map(|p| json!({
            "urutan": p.urutan,
            "jabatan": jabatan_umum(&p.jabatan),
            "status": p.status,
            "waktu": p.waktu,
        })).collect::<Vec<_>>(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    struct MockDb {
        users: Vec<User>,
    }

    impl TtdLookup for MockDb {
        fn active_user(&self, id: i64) -> Result<Option<User>> {
            Ok(self.users.iter().find(|u| u.id == id && u.active).cloned())
        }
    }

    fn user(id: i64, role: &str, active: bool) -> User {
        User {
            id,
            username: format!("staf{id}"),
            name: format!("Jabatan Uji {id}"),
            role: role.into(),
            active,
            must_change: false,
            revision: 1,
        }
    }

    fn db_uji() -> MockDb {
        MockDb {
            users: vec![
                user(1, "koordinator", true),
                user(2, "wakakur", true),
                user(3, "kepala", true),
                user(4, "guru", false),
                user(5, "guru", true),
            ],
        }
    }

    fn goresan_sah() -> Goresan {
        Goresan {
            garis: vec![vec![[100, 200], [400, 500], [800, 300]]],
            teks: String::new(),
        }
    }

    #[test]
    fn letak_tidak_boleh_bertumpuk() {
        let l = |halaman, x, y, lebar| Letak {
            halaman,
            x,
            y,
            lebar,
        };
        assert!(bertumpuk(&l(1, 0.64, 0.78, 0.28), &l(1, 0.64, 0.78, 0.28)));
        assert!(bertumpuk(&l(1, 0.60, 0.80, 0.28), &l(1, 0.64, 0.78, 0.28)));
        // Posisi bersebelahan, halaman lain, dan lembar pengesahan tetap boleh.
        assert!(!bertumpuk(&l(1, 0.36, 0.78, 0.28), &l(1, 0.64, 0.78, 0.28)));
        assert!(!bertumpuk(&l(1, 0.64, 0.44, 0.28), &l(1, 0.64, 0.78, 0.28)));
        assert!(!bertumpuk(&l(1, 0.64, 0.78, 0.28), &l(2, 0.64, 0.78, 0.28)));
        assert!(!bertumpuk(&l(0, 0.0, 0.0, 0.25), &l(0, 0.0, 0.0, 0.25)));
    }

    fn letak_sah(halaman: u32) -> Letak {
        Letak {
            halaman,
            x: 0.1,
            y: 0.2,
            lebar: 0.3,
        }
    }

    fn pasang_berkas(doc: &mut DokumenTtd) {
        doc.asal = Some(BerkasPdf {
            sha256: "a".repeat(64),
            ukuran: 1024,
            halaman: 3,
            kunci_r2: "ttd/1/asal.pdf".into(),
            diunggah: 1_700_000_000,
        });
    }

    fn buat_dua_penanda(db: &MockDb) -> DokumenTtd {
        let pembuat = &db.users[0];
        let mut doc = buat_dokumen(
            db,
            pembuat,
            1,
            "TTD-0001".into(),
            "0123456789abcdef0123456789abcdef".into(),
            BuatTtd {
                judul: "Surat Keputusan Jadwal Ujian".into(),
                jenis: "sk".into(),
                rujukan: "AJ-0007".into(),
                penanda: vec![
                    PenandaInput {
                        user_id: 2,
                        jabatan: "Wakil Kepala Kurikulum".into(),
                    },
                    PenandaInput {
                        user_id: 3,
                        jabatan: "Kepala Madrasah".into(),
                    },
                ],
            },
            1_700_000_000,
        )
        .unwrap();
        pasang_berkas(&mut doc);
        doc
    }

    fn aksi_tanda(revision: i64, sha: &str) -> AksiTtd {
        AksiTtd {
            aksi: "tanda".into(),
            revision,
            sha256: Some(sha.into()),
            password: Some("sandi-rahasia-uji".into()),
            setuju: Some(true),
            goresan: Some(goresan_sah()),
            letak: Some(letak_sah(0)),
            alasan: None,
        }
    }

    #[test]
    fn urutan_giliran_dan_selesai() {
        let db = db_uji();
        let mut doc = buat_dua_penanda(&db);
        let h1 = terapkan_aksi(
            &db,
            &db.users[0],
            &mut doc,
            AksiTtd {
                aksi: "kirim".into(),
                revision: 1,
                sha256: None,
                password: None,
                setuju: None,
                goresan: None,
                letak: None,
                alasan: None,
            },
            1_700_000_010,
        )
        .unwrap();
        assert!(!h1.perlu_cap);
        assert!(!h1.label.is_empty());
        assert!(h1.catatan.is_empty());
        assert_eq!(doc.tahap, "Menunggu");
        assert_eq!(doc.giliran, Some(0));

        // Penanda ke-2 tidak boleh mendahului (bukan giliran)
        let err = terapkan_aksi(
            &db,
            &db.users[2],
            &mut doc,
            aksi_tanda(2, &"a".repeat(64)),
            10,
        );
        assert_eq!(err.err().unwrap().0, StatusCode::FORBIDDEN);

        // Penanda ke-1 menandatangani
        let h2 = terapkan_aksi(
            &db,
            &db.users[1],
            &mut doc,
            aksi_tanda(2, &"a".repeat(64)),
            20,
        )
        .unwrap();
        assert!(!h2.perlu_cap);
        assert_eq!(doc.tahap, "Menunggu");
        assert_eq!(doc.giliran, Some(1));

        // Penanda ke-1 mencoba tanda tangan dua kali
        let err2 = terapkan_aksi(
            &db,
            &db.users[1],
            &mut doc,
            aksi_tanda(3, &"a".repeat(64)),
            25,
        );
        assert_eq!(err2.err().unwrap().0, StatusCode::UNPROCESSABLE_ENTITY);

        // Penanda ke-2 menandatangani -> Selesai & perlu cap
        let h3 = terapkan_aksi(
            &db,
            &db.users[2],
            &mut doc,
            aksi_tanda(3, &"a".repeat(64)),
            30,
        )
        .unwrap();
        assert!(h3.perlu_cap);
        assert_eq!(doc.tahap, "Selesai");
        assert_eq!(doc.giliran, None);

        // Batal setelah selesai harus ditolak
        let err_batal = terapkan_aksi(
            &db,
            &db.users[0],
            &mut doc,
            AksiTtd {
                aksi: "batal".into(),
                revision: 4,
                sha256: None,
                password: None,
                setuju: None,
                goresan: None,
                letak: None,
                alasan: Some("Coba batal".into()),
            },
            40,
        );
        assert_eq!(err_batal.err().unwrap().0, StatusCode::UNPROCESSABLE_ENTITY);
    }

    #[test]
    fn goresan_dihapus_bila_ditolak_atau_dibatalkan() {
        let db = db_uji();
        for (aksi, pelaku) in [("tolak", 2), ("batal", 0)] {
            let mut doc = buat_dua_penanda(&db);
            pasang_berkas(&mut doc);
            doc.tahap = "Menunggu".into();
            doc.giliran = Some(1);
            doc.penanda[0].goresan = Some(goresan_sah());
            doc.penanda[1].user_id = db.users[pelaku].id;
            let req = AksiTtd {
                aksi: aksi.into(),
                revision: doc.revisi,
                sha256: None,
                password: None,
                setuju: None,
                goresan: None,
                letak: None,
                alasan: Some("Perlu diperbaiki".into()),
            };
            assert!(terapkan_aksi(&db, &db.users[pelaku], &mut doc, req, 1).is_ok());
            assert!(doc.penanda.iter().all(|p| p.goresan.is_none()));
        }
    }

    #[test]
    fn revisi_lama_dan_hash_berbeda() {
        let db = db_uji();
        let mut doc = buat_dua_penanda(&db);
        terapkan_aksi(
            &db,
            &db.users[0],
            &mut doc,
            AksiTtd {
                aksi: "kirim".into(),
                revision: 1,
                sha256: None,
                password: None,
                setuju: None,
                goresan: None,
                letak: None,
                alasan: None,
            },
            10,
        )
        .unwrap();

        // Revisi lama -> 409 Conflict
        let err_rev = terapkan_aksi(
            &db,
            &db.users[1],
            &mut doc,
            aksi_tanda(1, &"a".repeat(64)),
            20,
        );
        assert_eq!(err_rev.err().unwrap().0, StatusCode::CONFLICT);

        // Hash berbeda -> 422
        let err_hash = terapkan_aksi(
            &db,
            &db.users[1],
            &mut doc,
            aksi_tanda(2, &"b".repeat(64)),
            20,
        );
        assert_eq!(err_hash.err().unwrap().0, StatusCode::UNPROCESSABLE_ENTITY);
    }

    #[test]
    fn penanda_ganda_dan_akun_nonaktif() {
        let db = db_uji();
        // Penanda ganda
        let dup = buat_dokumen(
            &db,
            &db.users[0],
            1,
            "TTD-0001".into(),
            "0123456789abcdef0123456789abcdef".into(),
            BuatTtd {
                judul: "Dokumen Duplikat".into(),
                jenis: "surat".into(),
                rujukan: String::new(),
                penanda: vec![
                    PenandaInput {
                        user_id: 2,
                        jabatan: "Wakakur".into(),
                    },
                    PenandaInput {
                        user_id: 2,
                        jabatan: "Wakakur Lagi".into(),
                    },
                ],
            },
            10,
        );
        assert_eq!(dup.err().unwrap().0, StatusCode::UNPROCESSABLE_ENTITY);

        // Akun nonaktif (id = 4)
        let nonaktif = buat_dokumen(
            &db,
            &db.users[0],
            2,
            "TTD-0002".into(),
            "fedcba9876543210fedcba9876543210".into(),
            BuatTtd {
                judul: "Dokumen Nonaktif".into(),
                jenis: "surat".into(),
                rujukan: String::new(),
                penanda: vec![PenandaInput {
                    user_id: 4,
                    jabatan: "Guru Nonaktif".into(),
                }],
            },
            10,
        );
        assert_eq!(nonaktif.err().unwrap().0, StatusCode::UNPROCESSABLE_ENTITY);
    }

    #[test]
    fn tolak_tanpa_alasan_dan_dengan_alasan() {
        let db = db_uji();
        let mut doc = buat_dua_penanda(&db);
        terapkan_aksi(
            &db,
            &db.users[0],
            &mut doc,
            AksiTtd {
                aksi: "kirim".into(),
                revision: 1,
                sha256: None,
                password: None,
                setuju: None,
                goresan: None,
                letak: None,
                alasan: None,
            },
            10,
        )
        .unwrap();

        // Tolak tanpa alasan -> 422
        let kosong = terapkan_aksi(
            &db,
            &db.users[1],
            &mut doc,
            AksiTtd {
                aksi: "tolak".into(),
                revision: 2,
                sha256: None,
                password: None,
                setuju: None,
                goresan: None,
                letak: None,
                alasan: Some("   ".into()),
            },
            15,
        );
        assert_eq!(kosong.err().unwrap().0, StatusCode::UNPROCESSABLE_ENTITY);

        // Tolak dengan alasan -> Ditolak
        terapkan_aksi(
            &db,
            &db.users[1],
            &mut doc,
            AksiTtd {
                aksi: "tolak".into(),
                revision: 2,
                sha256: None,
                password: None,
                setuju: None,
                goresan: None,
                letak: None,
                alasan: Some("Nomor surat belum sesuai.".into()),
            },
            20,
        )
        .unwrap();
        assert_eq!(doc.tahap, "Ditolak");
        assert_eq!(doc.alasan, "Nomor surat belum sesuai.");
    }

    #[test]
    fn batas_garis_titik_dan_mode_teks() {
        // Lebih dari 40 garis -> ditolak
        let terlalu_banyak_garis = Goresan {
            garis: vec![vec![[0, 0], [10, 10]]; MAX_GARIS + 1],
            teks: String::new(),
        };
        assert!(validasi_goresan(&terlalu_banyak_garis).is_err());

        // Lebih dari 1.500 titik -> ditolak
        let terlalu_banyak_titik = Goresan {
            garis: vec![
                vec![[10, 10]; 501],
                vec![[20, 20]; 500],
                vec![[30, 30]; 500],
            ],
            teks: String::new(),
        };
        assert!(validasi_goresan(&terlalu_banyak_titik).is_err());

        // Koordinat > 1000 -> ditolak
        let luar_batas = Goresan {
            garis: vec![vec![[0, 0], [1001, 500]]],
            teks: String::new(),
        };
        assert!(validasi_goresan(&luar_batas).is_err());

        // Tepat batas 40 garis dan 1.500 titik -> diterima (cek juga < 24 KB)
        let mut garis = vec![vec![[1, 1]; 37]; 39];
        garis.push(vec![[2, 2]; 57]); // 39*37 + 57 = 1500
        let pas = Goresan {
            garis,
            teks: String::new(),
        };
        assert!(validasi_goresan(&pas).is_ok());

        // Mode ketik nama tanpa menggambar -> diterima
        let teks_saja = Goresan {
            garis: Vec::new(),
            teks: "Wakil Kepala Kurikulum".into(),
        };
        assert!(validasi_goresan(&teks_saja).is_ok());

        // Kosong keduanya -> ditolak
        let kosong = Goresan {
            garis: Vec::new(),
            teks: " ".into(),
        };
        assert!(validasi_goresan(&kosong).is_err());
    }

    #[test]
    fn hak_lihat_dan_tampilan_cek_tanpa_data_pribadi() {
        let db = db_uji();
        let doc = buat_dua_penanda(&db);
        assert!(boleh_lihat(&db.users[0], &doc)); // pembuat
        assert!(boleh_lihat(&db.users[1], &doc)); // penanda & wakakur
        assert!(boleh_lihat(&db.users[2], &doc)); // penanda & kepala
        assert!(!boleh_lihat(&db.users[4], &doc)); // guru lain -> tidak boleh lihat

        let cek = tampilan_cek(&doc);
        assert_eq!(cek["kode"], "TTD-0001");
        assert_eq!(cek["status"], "Draf");
        assert!(cek.get("judul").is_none());
        assert!(cek.get("pembuat").is_none());
        assert!(cek.get("pembuat_nama").is_none());
        assert!(cek["penanda"][0].get("nama").is_none());
        assert!(cek["penanda"][0].get("user_id").is_none());
        assert_eq!(cek["penanda"][0]["jabatan"], "Wakil Kepala Madrasah");
    }

    #[test]
    fn rantai_log_dan_ringkas_detail() {
        let db = db_uji();
        let doc = buat_dua_penanda(&db);
        assert!(kode_cek_sah(&doc.cek));
        assert!(!kode_cek_sah("pendek"));

        let l1 = buat_log(
            1,
            doc.id,
            100,
            &db.users[0],
            "Membuat draf",
            "",
            1,
            "",
            hash_awal_log(),
        );
        let l2 = buat_log(
            2,
            doc.id,
            110,
            &db.users[0],
            "Mengunggah PDF",
            "",
            2,
            &"a".repeat(64),
            l1.hash.clone(),
        );
        let mut logs = vec![l1, l2];
        assert!(verifikasi_rantai_log(&logs));
        let ringkas = ringkas_untuk(&doc, &db.users[0]);
        assert_eq!(ringkas["kode"], "TTD-0001");
        let detail = detail_untuk(&doc, &logs, &db.users[0]);
        assert_eq!(detail["jejak_utuh"], true);
        assert_eq!(MAX_PDF_BYTES, 5 * 1024 * 1024);

        // Mengubah isi log harus merusak verifikasi rantai
        logs[0].catatan = "diubah".into();
        assert!(!verifikasi_rantai_log(&logs));
    }

    #[test]
    fn halaman_periksa_tidak_memuat_data_pribadi() {
        let db = db_uji();
        let mut doc = buat_dua_penanda(&db);
        doc.penanda[0].jabatan = "Wakil Kepala Kurikulum Bapak Contoh".into();
        doc.penanda[1].jabatan = "Contoh Nama Orang".into();
        doc.penanda[0].goresan = Some(goresan_sah());
        let cek = tampilan_cek(&doc);
        assert_eq!(cek["penanda"][0]["jabatan"], "Wakil Kepala Madrasah");
        assert_eq!(cek["penanda"][1]["jabatan"], "Penanda tangan");
        let teks = cek.to_string();
        for rahasia in [
            "Contoh",
            "Jabatan Uji",
            "Surat Keputusan",
            "AJ-0007",
            "user_id",
            "garis",
            "ttd/",
            "kunci",
        ] {
            assert!(!teks.contains(rahasia), "{rahasia}");
        }
    }
}
