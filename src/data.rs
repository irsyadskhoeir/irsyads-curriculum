//! Bentuk isi situs dan pemeriksaannya. Dipakai oleh halaman, editor, dan tes.
use serde::{de::DeserializeOwned, Deserialize, Serialize};

/// Kedudukan dokumen. Usulan tidak boleh tampil seolah-olah sudah disahkan.
#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum Status {
    BelumAda,
    Usulan,
    Disahkan,
}

impl Status {
    pub const SEMUA: [Self; 3] = [Self::BelumAda, Self::Usulan, Self::Disahkan];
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

/// Satu berkas isi. Berkas yang tidak lolos pemeriksaan tidak pernah ditampilkan.
pub trait Isi: DeserializeOwned + Serialize + Clone + PartialEq + Send + Sync + 'static {
    /// # Errors
    /// Kalimat yang menjelaskan apa yang harus diperbaiki.
    fn periksa(&self) -> Result<(), String>;

    /// Dijalankan sebelum menulis, misalnya mengurutkan kegiatan.
    fn rapikan(&mut self) {}

    /// # Errors
    /// Bila teks bukan JSON yang dikenal atau isinya tidak lolos pemeriksaan.
    fn baca(teks: &str) -> Result<Self, String> {
        let isi: Self =
            serde_json::from_str(teks).map_err(|e| format!("Berkas tidak terbaca: {e}"))?;
        isi.periksa()?;
        tanpa_kontak(teks)?;
        Ok(isi)
    }

    /// Teks JSON yang rapi untuk disimpan di GitHub.
    ///
    /// # Errors
    /// Bila isinya belum lolos pemeriksaan.
    fn tulis(&self) -> Result<String, String> {
        let mut isi = self.clone();
        isi.rapikan();
        isi.periksa()?;
        let teks = serde_json::to_string_pretty(&isi).map_err(|e| e.to_string())? + "\n";
        tanpa_kontak(&teks)?;
        Ok(teks)
    }
}

/// Isi bersifat publik: alamat email dan nomor panjang (telepon, NIP, NISN) ditolak.
fn tanpa_kontak(teks: &str) -> Result<(), String> {
    if teks.contains('@') {
        return Err("Hapus alamat email. Isi ini bisa dibaca siapa saja.".into());
    }
    let mut deret = 0;
    for c in teks.chars().filter(|c| !matches!(c, ' ' | '-' | '.')) {
        deret = if c.is_ascii_digit() { deret + 1 } else { 0 };
        // Rentang dua tahun atau dua tanggal bisa mencapai delapan angka; nomor telepon sepuluh.
        if deret >= 10 {
            return Err("Ada nomor yang mirip nomor telepon atau nomor induk. Hapus dulu.".into());
        }
    }
    Ok(())
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Kalender {
    pub tahun: String,
    pub status: Status,
    pub versi: String,
    pub sumber: String,
    pub kegiatan: Vec<Kegiatan>,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Kegiatan {
    pub mulai: String,
    pub selesai: String,
    pub judul: String,
    pub jenis: Jenis,
    pub kepastian: Kepastian,
    #[serde(default)]
    pub catatan: String,
}

impl Isi for Kalender {
    fn rapikan(&mut self) {
        self.kegiatan.sort_by(|a, b| a.mulai.cmp(&b.mulai));
    }

    fn periksa(&self) -> Result<(), String> {
        if (self.status == Status::BelumAda) != self.kegiatan.is_empty() {
            return Err("Status \"Belum tersedia\" hanya untuk kalender yang kosong.".into());
        }
        if self.status != Status::BelumAda
            && (self.versi.trim().is_empty() || self.sumber.trim().is_empty())
        {
            return Err("Isi versi dan sumber kalender.".into());
        }
        for e in &self.kegiatan {
            if e.judul.trim().is_empty() {
                return Err(format!("Kegiatan tanggal {} belum punya judul.", e.mulai));
            }
            if tanggal(&e.mulai).is_none() || tanggal(&e.selesai).is_none() {
                return Err(format!("Tanggal \"{}\" belum benar.", e.judul));
            }
            if e.mulai > e.selesai {
                return Err(format!("\"{}\" selesai sebelum dimulai.", e.judul));
            }
        }
        if !self.kegiatan.windows(2).all(|w| w[0].mulai <= w[1].mulai) {
            return Err("Kegiatan belum urut menurut tanggal mulai.".into());
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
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

/// Seberapa pasti jadwal satu kegiatan.
#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum Kepastian {
    Tetap,
    Rencana,
    Konfirmasi,
    Portal,
    Lewat,
}

impl Kepastian {
    pub const SEMUA: [Self; 5] = [
        Self::Tetap,
        Self::Rencana,
        Self::Konfirmasi,
        Self::Portal,
        Self::Lewat,
    ];
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::Tetap => "Tetap",
            Self::Rencana => "Rencana",
            Self::Konfirmasi => "Menunggu konfirmasi",
            Self::Portal => "Menurut portal pendaftaran",
            Self::Lewat => "Jadwal terdahulu",
        }
    }
}

/// Daftar isi buku SOP. Isi setiap dokumen ada di `content/sop/<kode>.json`.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct BukuSop {
    pub judul: String,
    pub status: Status,
    pub versi: String,
    pub dokumen: Vec<Sop>,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Sop {
    pub kode: String,
    pub judul: String,
    pub bab: String,
    pub status: Status,
}

/// Bagian alamat: huruf kecil, angka, dan tanda hubung.
#[must_use]
pub fn kode_sah(kode: &str) -> bool {
    !kode.is_empty()
        && kode
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

impl Isi for BukuSop {
    fn periksa(&self) -> Result<(), String> {
        if (self.status == Status::BelumAda) != self.dokumen.is_empty() {
            return Err("Status \"Belum tersedia\" hanya untuk buku yang kosong.".into());
        }
        for (i, d) in self.dokumen.iter().enumerate() {
            if !kode_sah(&d.kode) {
                return Err(format!(
                    "Kode \"{}\" hanya boleh berisi huruf kecil, angka, dan tanda hubung.",
                    d.kode
                ));
            }
            if d.judul.trim().is_empty() || d.bab.trim().is_empty() {
                return Err(format!("Isi judul dan bab untuk {}.", d.kode));
            }
            if self.dokumen[..i].iter().any(|x| x.kode == d.kode) {
                return Err(format!("Kode {} dipakai dua kali.", d.kode));
            }
            if self.status == Status::Disahkan && d.status != Status::Disahkan {
                return Err(format!(
                    "Buku belum bisa disahkan karena {} masih usulan.",
                    d.kode
                ));
            }
        }
        Ok(())
    }
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Dokumen {
    pub bagian: Vec<Bagian>,
    pub langkah: Vec<Langkah>,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Bagian {
    pub judul: String,
    pub isi: Vec<String>,
    /// Baris pertama adalah kepala tabel.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tabel: Vec<Vec<String>>,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Langkah {
    pub kegiatan: String,
    pub pelaksana: Vec<String>,
    pub keputusan: bool,
    pub kelengkapan: String,
    pub waktu: String,
    pub hasil: String,
}

impl Isi for Dokumen {
    fn periksa(&self) -> Result<(), String> {
        if self.bagian.is_empty() && self.langkah.is_empty() {
            return Err("Dokumen masih kosong.".into());
        }
        for b in &self.bagian {
            if b.isi.is_empty() && b.tabel.is_empty() {
                return Err(format!("Bagian \"{}\" masih kosong.", b.judul));
            }
            if b.tabel.iter().any(|r| r.len() != b.tabel[0].len()) {
                return Err(format!("Jumlah kolom tabel \"{}\" tidak sama.", b.judul));
            }
        }
        if let Some(i) = self
            .langkah
            .iter()
            .position(|l| l.kegiatan.trim().is_empty() || l.pelaksana.is_empty())
        {
            return Err(format!(
                "Langkah {} belum punya kegiatan atau pelaksana.",
                i + 1
            ));
        }
        Ok(())
    }
}

/// Daftar SOP yang ikut dibangun; menentukan halaman yang punya berkas sendiri.
///
/// # Panics
/// Bila `content/sop.json` rusak; tes menangkapnya sebelum rilis.
#[must_use]
pub fn sop() -> BukuSop {
    BukuSop::baca(include_str!("../content/sop.json")).expect("sop.json")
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
    fn isi_siap_tayang() {
        let akar = concat!(env!("CARGO_MANIFEST_DIR"), "/content/");
        let teks = |nama: &str| std::fs::read_to_string(format!("{akar}{nama}")).expect(nama);
        Kalender::baca(&teks("kalender.json")).unwrap();
        let buku = BukuSop::baca(&teks("sop.json")).unwrap();
        for d in &buku.dokumen {
            Dokumen::baca(&teks(&format!("sop/{}.json", d.kode)))
                .unwrap_or_else(|e| panic!("{}: {e}", d.kode));
        }
        let berkas = std::fs::read_dir(format!("{akar}sop")).map_or(0, Iterator::count);
        assert_eq!(
            berkas,
            buku.dokumen.len(),
            "berkas SOP tanpa nama di daftar isi"
        );
    }

    /// Editor menulis bentuk yang sama dengan berkas di repo, jadi perubahan kecil tetap kecil.
    #[test]
    fn tulis_ulang_tidak_mengubah_berkas() {
        let kalender = include_str!("../content/kalender.json");
        assert_eq!(Kalender::baca(kalender).unwrap().tulis().unwrap(), kalender);
        let satu = include_str!("../content/sop/a-05.json");
        assert_eq!(Dokumen::baca(satu).unwrap().tulis().unwrap(), satu);
    }

    #[test]
    fn isi_yang_salah_ditolak() {
        let mut k = Kalender::baca(include_str!("../content/kalender.json")).unwrap();
        k.kegiatan[0].selesai = "2020-01-01".into();
        assert!(k.tulis().is_err());
        let mut b = sop();
        b.dokumen[1].kode = b.dokumen[0].kode.clone();
        assert!(b.tulis().is_err());
        let mut d = Dokumen::baca(include_str!("../content/sop/a-05.json")).unwrap();
        d.bagian[0].isi[0] = "Hubungi 0812 3456 7890".into();
        assert!(d.tulis().is_err());
        d.bagian[0].isi[0] = "Kirim ke orang@contoh.id".into();
        assert!(d.tulis().is_err());
    }
}
