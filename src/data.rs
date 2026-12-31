//! Isi situs. Kedua berkas JSON diperiksa oleh tes sebelum boleh dirilis.
use serde::Deserialize;

/// Kedudukan dokumen. Usulan tidak boleh tampil seolah-olah sudah disahkan.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum Status {
    BelumAda,
    Usulan,
    Disahkan,
}

impl Status {
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::BelumAda => "Belum tersedia",
            Self::Usulan => "Usulan, belum disahkan",
            Self::Disahkan => "Sudah disahkan",
        }
    }
    #[must_use]
    pub fn kelas(self) -> &'static str {
        match self {
            Self::BelumAda => "status kosong",
            Self::Usulan => "status usulan",
            Self::Disahkan => "status sah",
        }
    }
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Kalender {
    pub tahun: String,
    pub status: Status,
    pub versi: String,
    pub sumber: String,
    pub kegiatan: Vec<Kegiatan>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Kegiatan {
    pub mulai: String,
    pub selesai: String,
    pub judul: String,
    pub jenis: Jenis,
    #[serde(default)]
    pub catatan: String,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum Jenis {
    Belajar,
    Penilaian,
    Libur,
    Kegiatan,
}

impl Jenis {
    pub const SEMUA: [Self; 4] = [Self::Belajar, Self::Penilaian, Self::Libur, Self::Kegiatan];
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::Belajar => "Pembelajaran",
            Self::Penilaian => "Penilaian",
            Self::Libur => "Libur",
            Self::Kegiatan => "Kegiatan",
        }
    }
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BukuSop {
    pub judul: String,
    pub status: Status,
    pub versi: String,
    pub dokumen: Vec<Sop>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Sop {
    /// Bagian alamat: huruf kecil, angka, dan tanda hubung.
    pub kode: String,
    pub judul: String,
    pub status: Status,
    pub ringkasan: String,
    #[serde(default)]
    pub kata: String,
    #[serde(default)]
    pub formulir: Vec<String>,
    pub bagian: Vec<Bagian>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Bagian {
    pub judul: String,
    pub isi: Vec<String>,
}

/// # Panics
/// Bila `content/kalender.json` rusak; tes menangkapnya sebelum rilis.
#[must_use]
pub fn kalender() -> Kalender {
    serde_json::from_str(include_str!("../content/kalender.json")).expect("kalender.json")
}

/// # Panics
/// Bila `content/sop.json` rusak; tes menangkapnya sebelum rilis.
#[must_use]
pub fn sop() -> BukuSop {
    serde_json::from_str(include_str!("../content/sop.json")).expect("sop.json")
}

const BULAN: [&str; 12] = [
    "Januari",
    "Februari",
    "Maret",
    "April",
    "Mei",
    "Juni",
    "Juli",
    "Agustus",
    "September",
    "Oktober",
    "November",
    "Desember",
];

/// Membaca tanggal `2026-07-13` menjadi tahun, bulan, hari yang benar-benar ada.
#[must_use]
pub fn tanggal(teks: &str) -> Option<(u32, usize, u32)> {
    let bagian: Vec<&str> = teks.split('-').collect();
    let [t, b, h] = bagian[..] else { return None };
    if (t.len(), b.len(), h.len()) != (4, 2, 2) {
        return None;
    }
    let (t, b, h) = (
        t.parse::<u32>().ok()?,
        b.parse::<usize>().ok()?,
        h.parse::<u32>().ok()?,
    );
    let kabisat = t % 4 == 0 && (t % 100 != 0 || t % 400 == 0);
    let akhir = match b {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if kabisat => 29,
        2 => 28,
        _ => return None,
    };
    (1..=akhir).contains(&h).then_some((t, b, h))
}

/// Nama bulan dan tahun untuk judul kelompok.
#[must_use]
pub fn bulan(teks: &str) -> String {
    tanggal(teks).map_or_else(String::new, |(t, b, _)| format!("{} {t}", BULAN[b - 1]))
}

/// Rentang tanggal yang enak dibaca, tanpa mengulang bulan atau tahun yang sama.
#[must_use]
pub fn rentang(mulai: &str, selesai: &str) -> String {
    let (Some(a), Some(z)) = (tanggal(mulai), tanggal(selesai)) else {
        return String::new();
    };
    let (nama_a, nama_z) = (BULAN[a.1 - 1], BULAN[z.1 - 1]);
    if a == z {
        format!("{} {nama_a} {}", a.2, a.0)
    } else if (a.0, a.1) == (z.0, z.1) {
        format!("{} sampai {} {nama_a} {}", a.2, z.2, a.0)
    } else if a.0 == z.0 {
        format!("{} {nama_a} sampai {} {nama_z} {}", a.2, z.2, a.0)
    } else {
        format!("{} {nama_a} {} sampai {} {nama_z} {}", a.2, a.0, z.2, z.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tanggal_yang_tidak_ada_ditolak() {
        assert!(tanggal("2028-02-29").is_some());
        for salah in [
            "2027-02-29",
            "2026-13-01",
            "2026-04-31",
            "2026-7-1",
            "",
            "2026-07-13-1",
        ] {
            assert!(tanggal(salah).is_none(), "{salah}");
        }
    }

    #[test]
    fn rentang_tidak_mengulang_bulan_dan_tahun() {
        assert_eq!(rentang("2026-07-13", "2026-07-13"), "13 Juli 2026");
        assert_eq!(
            rentang("2026-07-13", "2026-07-17"),
            "13 sampai 17 Juli 2026"
        );
        assert_eq!(
            rentang("2026-09-28", "2026-10-02"),
            "28 September sampai 2 Oktober 2026"
        );
        assert_eq!(
            rentang("2026-12-21", "2027-01-03"),
            "21 Desember 2026 sampai 3 Januari 2027"
        );
    }

    #[test]
    fn kalender_siap_tayang() {
        let k = kalender();
        assert_eq!(k.status == Status::BelumAda, k.kegiatan.is_empty());
        if k.status != Status::BelumAda {
            assert!(
                !k.versi.is_empty() && !k.sumber.is_empty(),
                "versi dan sumber wajib diisi"
            );
        }
        for e in &k.kegiatan {
            assert!(
                tanggal(&e.mulai).is_some() && tanggal(&e.selesai).is_some(),
                "{e:?}"
            );
            assert!(e.mulai <= e.selesai && !e.judul.trim().is_empty(), "{e:?}");
        }
        assert!(
            k.kegiatan.windows(2).all(|w| w[0].mulai <= w[1].mulai),
            "urutkan menurut tanggal mulai"
        );
    }

    #[test]
    fn sop_siap_tayang() {
        let buku = sop();
        assert_eq!(buku.status == Status::BelumAda, buku.dokumen.is_empty());
        let mut kode: Vec<_> = buku.dokumen.iter().map(|d| d.kode.as_str()).collect();
        for k in &kode {
            assert!(
                !k.is_empty()
                    && k.bytes()
                        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-'),
                "{k}"
            );
        }
        kode.sort_unstable();
        kode.dedup();
        assert_eq!(kode.len(), buku.dokumen.len(), "kode SOP harus berbeda");
        for d in &buku.dokumen {
            assert!(
                d.status != Status::BelumAda && !d.bagian.is_empty(),
                "{}",
                d.kode
            );
            assert!(
                buku.status != Status::Disahkan || d.status == Status::Disahkan,
                "{} masih usulan",
                d.kode
            );
        }
    }

    /// Repo ini publik: alamat email dan nomor panjang (telepon, NIP, NISN) tidak boleh masuk isi.
    #[test]
    fn isi_tanpa_kontak_atau_nomor_induk() {
        for isi in [
            include_str!("../content/kalender.json"),
            include_str!("../content/sop.json"),
        ] {
            assert!(!isi.contains('@'));
            let mut deret = 0;
            for c in isi.chars().filter(|c| !matches!(c, ' ' | '-' | '.')) {
                deret = if c.is_ascii_digit() { deret + 1 } else { 0 };
                assert!(deret < 10, "nomor terlalu panjang di isi");
            }
        }
    }
}
