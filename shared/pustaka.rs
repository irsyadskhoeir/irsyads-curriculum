//! Buku privat: siapa yang boleh membuka dan ke mana pembaca diarahkan.
//! Berkas buku tidak pernah dikirim dari situs. Google Drive memeriksa izin pembaca sekali lagi.
use super::*;
use rules::Lookup;
use std::collections::BTreeMap;

/// Kunci buku pada alamat dan nama konfigurasi server yang menyimpan ID Google Drive.
pub const BUKU: [(&str, &str); 7] = [
    ("1", "GDRIVE_BUKU_01"),
    ("2", "GDRIVE_BUKU_02"),
    ("3", "GDRIVE_BUKU_03"),
    ("4", "GDRIVE_BUKU_04"),
    ("5", "GDRIVE_BUKU_05"),
    ("6", "GDRIVE_BUKU_06"),
    (GABUNGAN, "GDRIVE_BUKU_GABUNGAN"),
];
const GABUNGAN: &str = "gabungan";
/// Anggaran dan SDM tidak dibuka untuk seluruh guru. Izin guru diberikan per akun.
const TERBATAS: [&str; 3] = ["2", "6", GABUNGAN];
const PERAN: [&str; 5] = ["kepala", "wakakur", "koordinator", "guru", "admin"];
const SIAPKAN: ErrMsg = ErrMsg(
    StatusCode::NOT_FOUND,
    "Dokumen sedang disiapkan. Akses belum tersedia.",
);
const TERTUTUP: ErrMsg = ErrMsg(
    StatusCode::FORBIDDEN,
    "Akun Anda belum mendapat izin membaca buku ini.",
);

#[derive(Serialize, Deserialize, Clone, Default)]
#[serde(deny_unknown_fields)]
pub struct Izin {
    pub peran: Vec<String>,
    pub akun: Vec<i64>,
}
/// Matriks izin. Buku tanpa entri tertutup untuk semua orang, termasuk admin.
#[derive(Serialize, Deserialize, Clone, Default)]
#[serde(deny_unknown_fields)]
pub struct Akses {
    pub revisi: i64,
    pub buku: BTreeMap<String, Izin>,
}

/// Satu-satunya lampiran yang dilayani dari penyimpanan situs. Buku tidak termasuk.
pub fn media_boleh(nama: &str) -> bool {
    matches!(
        nama,
        "sop.json" | "paparan.json" | "paparan.pdf" | "audit.pdf" | "formulir.zip"
    ) || nama
        .strip_prefix("F-")
        .and_then(|s| s.strip_suffix(".pdf"))
        .is_some_and(|n| {
            n.len() == 2
                && n.bytes().all(|b| b.is_ascii_digit())
                && n.parse::<u8>().is_ok_and(|n| (1..=31).contains(&n))
        })
}
fn terdaftar(a: &Akses, u: &User, buku: &str) -> bool {
    a.buku.get(buku).is_some_and(|i| {
        i.akun.contains(&u.id)
            || (i.peran.contains(&u.role) && !(u.role == "guru" && TERBATAS.contains(&buku)))
    })
}

/// Perubahan tugas dan penonaktifan tidak boleh mewariskan izin per akun.
/// Pemanggil mencatat revisi ini dalam transaksi yang sama dengan perubahan akun.
pub fn cabut_akun(mut a: Akses, id: i64) -> Option<Akses> {
    let mut berubah = false;
    for i in a.buku.values_mut() {
        let sebelum = i.akun.len();
        i.akun.retain(|&pemilik| pemilik != id);
        berubah |= sebelum != i.akun.len();
    }
    if !berubah {
        return None;
    }
    a.buku
        .retain(|_, i| !(i.akun.is_empty() && i.peran.is_empty()));
    a.revisi += 1;
    Some(a)
}
/// Buku gabungan memuat semuanya, jadi pembacanya harus berhak atas keenam buku.
fn boleh(a: &Akses, u: &User, buku: &str) -> bool {
    u.active
        && !u.must_change
        && PERAN.contains(&u.role.as_str())
        && terdaftar(a, u, buku)
        && (buku != GABUNGAN || BUKU.iter().all(|b| terdaftar(a, u, b.0)))
}
/// Alamat penampil resmi. Nilai konfigurasi selain ID berkas dianggap belum tersedia.
fn alamat(id: &str) -> Option<String> {
    let id = id.trim();
    ((20..=100).contains(&id.len())
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"-_".contains(&b)))
    .then(|| format!("https://drive.google.com/file/d/{id}/view"))
}

/// Salah salin ID dari jilid lain tidak boleh membuka berkas dengan izin berbeda.
fn tujuan(nama: &str, drive: &impl Fn(&str) -> Option<String>) -> Option<String> {
    let id = drive(nama)?;
    let url = alamat(&id)?;
    let ganda = BUKU
        .iter()
        .any(|&(_, lain)| lain != nama && drive(lain).is_some_and(|s| s.trim() == id.trim()));
    (!ganda).then_some(url)
}
/// Tujuan pembaca. Izin diperiksa sebelum keadaan konfigurasi diungkapkan.
pub fn baca(
    a: &Akses,
    u: &User,
    buku: &str,
    drive: impl Fn(&str) -> Option<String>,
) -> Result<String> {
    let (_, nama) = BUKU.iter().find(|b| b.0 == buku).ok_or(ABSENT)?;
    if !boleh(a, u, buku) {
        return Err(TERTUTUP);
    }
    tujuan(nama, &drive).ok_or(SIAPKAN)
}
/// Keadaan setiap buku bagi satu pengguna. Matriks lengkap hanya untuk admin.
pub fn katalog(a: &Akses, u: &User, drive: impl Fn(&str) -> Option<String>) -> Value {
    let ids: BTreeMap<_, _> = BUKU
        .iter()
        .filter_map(|&(_, n)| drive(n).map(|id| (n, id)))
        .collect();
    let siap = |nama| tujuan(nama, &|k| ids.get(k).cloned()).is_some();
    let buku = BUKU
        .iter()
        .map(|(k, nama)| {
            let b = boleh(a, u, k);
            ((*k).to_string(), json!({"boleh":b,"siap":b && siap(nama)}))
        })
        .collect::<serde_json::Map<_, _>>();
    if !u.admin() || !u.active || u.must_change {
        return json!({"buku":buku});
    }
    let tautan = BUKU
        .iter()
        .map(|(k, nama)| ((*k).to_string(), json!(siap(nama))))
        .collect::<serde_json::Map<_, _>>();
    json!({"buku":buku,"akses":a,"tautan":tautan})
}
/// Memeriksa matriks baru dari admin. Revisi mencegah dua admin saling menimpa.
pub fn atur(db: &impl Lookup, u: &User, lama: &Akses, mut baru: Akses) -> Result<Akses> {
    if !u.admin() || !u.active || u.must_change {
        return Err(FORBID);
    }
    if baru.revisi != lama.revisi {
        return Err(CONFLICT);
    }
    for (buku, izin) in &mut baru.buku {
        if !BUKU.iter().any(|b| b.0 == buku) {
            return Err(bad("Buku tidak dikenal."));
        }
        izin.peran.sort();
        izin.peran.dedup();
        izin.akun.sort_unstable();
        izin.akun.dedup();
        if !izin.peran.iter().all(|p| PERAN.contains(&p.as_str())) {
            return Err(bad("Peran tidak dikenal."));
        }
        if TERBATAS.contains(&buku.as_str()) && izin.peran.iter().any(|p| p == "guru") {
            return Err(bad(
                "Buku II, Buku VI, dan Buku Terpadu tidak dibuka untuk seluruh guru. Pilih akun satu per satu.",
            ));
        }
        for id in &izin.akun {
            if db.active_role(*id)?.is_none() {
                return Err(bad("Pilih akun yang masih aktif."));
            }
        }
    }
    baru.buku
        .retain(|_, i| !(i.peran.is_empty() && i.akun.is_empty()));
    baru.revisi += 1;
    Ok(baru)
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Aktif;
    impl Lookup for Aktif {
        fn program_exists(&self, _: i64) -> Result<bool> {
            Ok(false)
        }
        fn active_role(&self, id: i64) -> Result<Option<String>> {
            Ok((id < 90).then(|| "guru".into()))
        }
    }
    fn orang(id: i64, role: &str) -> User {
        User {
            id,
            role: role.into(),
            username: String::new(),
            name: String::new(),
            active: true,
            must_change: false,
            revision: 1,
        }
    }
    fn matriks(isi: Value) -> Akses {
        serde_json::from_value(json!({"revisi":0,"buku":isi})).unwrap()
    }
    fn drive(nama: &str) -> Option<String> {
        Some(format!("contoh-ID-fiktif_0123456789-{nama}"))
    }
    fn status(h: &Result<String>) -> u16 {
        h.as_ref().map_or_else(|e| e.0.as_u16(), |_| 302)
    }

    #[test]
    fn tertutup_sampai_diberi_izin() {
        let kosong = Akses::default();
        for role in PERAN {
            for (k, _) in BUKU {
                assert_eq!(status(&baca(&kosong, &orang(1, role), k, drive)), 403);
            }
        }
        let a = matriks(json!({"1":{"peran":["guru"],"akun":[]},"2":{"peran":[],"akun":[7]}}));
        let h = baca(&a, &orang(1, "guru"), "1", drive).ok().unwrap();
        assert_eq!(
            h,
            "https://drive.google.com/file/d/contoh-ID-fiktif_0123456789-GDRIVE_BUKU_01/view"
        );
        assert_eq!(status(&baca(&a, &orang(1, "guru"), "2", drive)), 403);
        assert_eq!(status(&baca(&a, &orang(7, "guru"), "2", drive)), 302);
        assert_eq!(status(&baca(&a, &orang(1, "admin"), "1", drive)), 403);
        assert_eq!(status(&baca(&a, &orang(1, "guru"), "7", drive)), 404);
        let mut baru = orang(1, "guru");
        baru.must_change = true;
        assert_eq!(status(&baca(&a, &baru, "1", drive)), 403);
        baru.must_change = false;
        baru.active = false;
        assert_eq!(status(&baca(&a, &baru, "1", drive)), 403);
    }

    #[test]
    fn gabungan_memerlukan_keenam_buku() {
        let semua = json!({"peran":["wakakur"],"akun":[]});
        let mut isi = json!({"gabungan":semua,"1":semua,"2":semua,"3":semua,"4":semua,"5":semua});
        let u = orang(1, "wakakur");
        assert_eq!(
            status(&baca(&matriks(isi.clone()), &u, "gabungan", drive)),
            403
        );
        isi["6"] = semua;
        assert_eq!(status(&baca(&matriks(isi), &u, "gabungan", drive)), 302);
    }

    #[test]
    fn hanya_id_drive_yang_diterima() {
        let a = matriks(json!({"1":{"peran":["guru"],"akun":[]}}));
        let u = orang(1, "guru");
        for nilai in [
            "",
            "pendek",
            "https://drive.google.com/file/d/contoh-ID-fiktif_0123456789/view",
            "../../../contoh-ID-fiktif_0123456789",
            "contoh-ID-fiktif_0123456789?export=download",
            "contoh.example/contoh-ID-fiktif_0123",
        ] {
            assert_eq!(
                status(&baca(&a, &u, "1", |_| Some(nilai.into()))),
                404,
                "{nilai}"
            );
        }
        assert_eq!(status(&baca(&a, &u, "1", |_| None)), 404);
        // Tanpa izin, keadaan konfigurasi tidak terungkap.
        let k = katalog(&a, &orang(1, "koordinator"), drive);
        assert_eq!(k["buku"]["1"], json!({"boleh":false,"siap":false}));
        assert!(k.get("tautan").is_none() && k.get("akses").is_none());
        assert!(
            !katalog(&a, &orang(1, "admin"), drive)
                .to_string()
                .contains("fiktif")
        );
    }

    #[test]
    fn matriks_hanya_diatur_admin() {
        let lama = Akses::default();
        let coba = |role: &str, isi| {
            atur(&Aktif, &orang(1, role), &lama, matriks(isi)).map_err(|e| e.0.as_u16())
        };
        let guru = json!({"peran":["guru","guru"],"akun":[]});
        for role in ["kepala", "wakakur", "koordinator", "guru"] {
            assert_eq!(coba(role, json!({"1":guru})).err(), Some(403));
        }
        let a = coba("admin", json!({"1":guru,"3":{"peran":[],"akun":[]}}))
            .ok()
            .unwrap();
        assert_eq!((a.revisi, a.buku.len()), (1, 1));
        assert_eq!(a.buku["1"].peran, ["guru"]);
        for salah in [
            json!({"2":guru}),
            json!({"6":guru}),
            json!({"gabungan":guru}),
            json!({"9":guru}),
            json!({"1":{"peran":["tamu"],"akun":[]}}),
            json!({"1":{"peran":[],"akun":[99]}}),
        ] {
            assert_eq!(coba("admin", salah).err(), Some(422));
        }
        assert_eq!(
            atur(&Aktif, &orang(1, "admin"), &a, matriks(json!({})))
                .err()
                .map(|e| e.0.as_u16()),
            Some(409)
        );
    }

    #[test]
    fn id_tertukar_dan_izin_lama_tidak_membuka_buku_terbatas() {
        let a = matriks(json!({"1":{"peran":["guru"],"akun":[]},"2":{"peran":["guru"],"akun":[]}}));
        let guru = orang(1, "guru");
        let ganda = |_: &str| Some("contoh-ID-ganda_01234567".into());
        assert_eq!(status(&baca(&a, &guru, "1", ganda)), 404);
        assert_eq!(katalog(&a, &guru, ganda)["buku"]["1"]["siap"], false);
        assert_eq!(status(&baca(&a, &guru, "2", drive)), 403);
    }

    #[test]
    fn cabut_satu_akun_semua_jilid_tanpa_mengubah_peran() {
        let a = matriks(
            json!({"1":{"peran":["kepala"],"akun":[1,2]},"gabungan":{"peran":[],"akun":[1]}}),
        );
        let baru = cabut_akun(a, 1).unwrap();
        assert_eq!(baru.revisi, 1);
        assert_eq!(baru.buku["1"].akun, [2]);
        assert_eq!(baru.buku["1"].peran, ["kepala"]);
        assert!(!baru.buku.contains_key("gabungan"));
        assert!(cabut_akun(baru, 1).is_none());
    }

    #[test]
    fn buku_tidak_termasuk_lampiran() {
        for n in 1..=31 {
            assert!(media_boleh(&format!("F-{n:02}.pdf")));
        }
        for n in ["sop.json", "paparan.json", "paparan.pdf", "formulir.zip"] {
            assert!(media_boleh(n));
        }
        for n in [
            "buku.pdf",
            "buku-1.pdf",
            "buku-6.pdf",
            "BUKU.pdf",
            "cetak.pdf",
            "prosedur.pdf",
            "buku%2D1.pdf",
            "./buku.pdf",
            "sop.json/../buku.pdf",
            "F-00.pdf",
            "F-32.pdf",
            "F-+1.pdf",
            "F-1.pdf",
            "seed.json",
            "",
        ] {
            assert!(!media_boleh(n), "{n}");
        }
    }
}
