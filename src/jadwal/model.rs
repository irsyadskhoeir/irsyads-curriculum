//! Satu sumber jam kelas dan matriks. Nomor guru mengikuti urutan matriks sumber.
use serde::Deserialize;
use std::sync::OnceLock;

pub const HARI: [&str; 5] = ["Senin", "Selasa", "Rabu", "Kamis", "Jumat"];
pub const KELAS: [&str; 3] = ["X-1", "X-2", "X-3"];
pub const ASRAMA: [&str; 3] = ["Senin–Kamis", "Jumat", "Sabtu"];

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pekan {
    pub tahun: String,
    pub guru: Vec<Guru>,
    pub hari: [Vec<Slot>; 5],
    pub asrama: [Vec<Rutin>; 3],
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Slot {
    pub jp: u8,
    pub mulai: String,
    pub akhir: String,
    pub umum: String,
    /// Nomor pengampu dan nama pelajaran, berurutan untuk tiga kelas.
    /// Daftar kosong berarti kegiatan bersama.
    pub kelas: Vec<(usize, String)>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Guru {
    pub bidang: String,
    pub jp: usize,
    pub tugas: String,
    pub piket: Option<usize>,
}

impl Guru {
    pub fn bertugas(&self, hari: usize) -> bool {
        self.piket == Some(hari) || self.tugas.ends_with("piket tiap hari")
    }
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rutin {
    pub waktu: String,
    pub kegiatan: String,
    pub catatan: String,
}

pub fn pekan() -> &'static Pekan {
    static DATA: OnceLock<Pekan> = OnceLock::new();
    DATA.get_or_init(|| {
        serde_json::from_str(include_str!("pekan.json")).expect("Format jadwal diperiksa oleh tes")
    })
}

pub fn kode(n: usize) -> String {
    format!("G{n:02}")
}

#[derive(Clone, Debug, PartialEq)]
pub struct Blok {
    pub kelas: usize,
    pub awal: u8,
    pub akhir: u8,
    mulai: &'static str,
    selesai: &'static str,
}
impl Blok {
    pub fn waktu(&self) -> String {
        format!("{}–{}", self.mulai, self.selesai)
    }
    pub fn rentang(&self) -> String {
        if self.awal == self.akhir {
            self.awal.to_string()
        } else {
            format!("{}–{}", self.awal, self.akhir)
        }
    }
}

/// Gabungkan hanya JP yang bersebelahan, pada kelas yang sama, tanpa jeda.
pub fn per_hari(h: usize, nomor: usize) -> Vec<Blok> {
    let mut hasil: Vec<Blok> = Vec::new();
    for s in &pekan().hari[h] {
        if let Some(k) = s.kelas.iter().position(|(n, _)| *n == nomor) {
            if let Some(b) = hasil
                .last_mut()
                .filter(|b| b.kelas == k && b.selesai == s.mulai && b.akhir + 1 == s.jp)
            {
                b.akhir = s.jp;
                b.selesai = &s.akhir;
            } else {
                hasil.push(Blok {
                    kelas: k,
                    awal: s.jp,
                    akhir: s.jp,
                    mulai: &s.mulai,
                    selesai: &s.akhir,
                });
            }
        }
    }
    hasil
}

pub fn cocok(n: usize, g: &Guru, q: &str) -> bool {
    let alias = match g.bidang.as_str() {
        "SKI" => "sejarah kebudayaan islam",
        "Pend. Pancasila" => "pendidikan pancasila pkn ppkn",
        "PJOK" => "olahraga",
        "Bimbingan Konseling" => "bk",
        "Al-Qur'an Hadis" => "alquran al-quran",
        "Matematika" => "mtk",
        _ => "",
    };
    let piket = if g.piket.is_some() { "piket" } else { "" };
    let teks = format!("{} {} {alias} {} {piket}", kode(n), g.bidang, g.tugas).to_lowercase();
    q.to_lowercase()
        .split_whitespace()
        .all(|s| teks.contains(s))
}

pub fn alamat(h: usize, k: usize, jp: u8) -> String {
    format!(
        "{}/jadwal/?hari={}&kelas={}&jp={jp}#jp-{jp}",
        crate::DASAR,
        HARI[h].to_lowercase(),
        KELAS[k]
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    fn menit(s: &str) -> u16 {
        let (h, m) = s.split_once('.').unwrap();
        h.parse::<u16>().unwrap() * 60 + m.parse::<u16>().unwrap()
    }
    #[test]
    fn semua_kelas_dan_pengampu_sinkron() {
        let data = pekan();
        assert_eq!(data.guru.len(), 21);
        let mut kelas = [0; 3];
        let mut beban = vec![0; data.guru.len()];
        for (h, hari) in data.hari.iter().enumerate() {
            let mut akhir = 0;
            let mut jp = 0;
            for s in hari {
                assert!(menit(&s.mulai) >= akhir);
                akhir = menit(&s.akhir);
                assert!(akhir > menit(&s.mulai));
                if s.jp > 0 {
                    jp += 1;
                    assert_eq!(s.jp, jp);
                    assert_eq!(akhir - menit(&s.mulai), 40);
                }
                if s.kelas.is_empty() {
                    assert_ne!(s.umum, "");
                    assert!(s.jp == 0 || (h == 0 && s.jp == 1));
                } else {
                    assert!(s.umum.is_empty() && s.jp > 0);
                    assert_eq!(s.kelas.len(), 3);
                    let mut terisi = std::collections::HashSet::new();
                    for (k, (n, nama)) in s.kelas.iter().enumerate() {
                        assert!(terisi.insert(n), "Pengampu mengajar dua kelas sekaligus");
                        assert_ne!(nama, "");
                        kelas[k] += 1;
                        beban[n - 1] += 1;
                    }
                }
            }
            assert_eq!(jp, [10, 11, 10, 11, 9][h]);
        }
        assert_eq!(kelas, [50; 3]);
        for (i, g) in data.guru.iter().enumerate() {
            assert_eq!(beban[i], g.jp);
            let total: usize = (0..5)
                .flat_map(|h| per_hari(h, i + 1))
                .map(|b| usize::from(b.akhir - b.awal + 1))
                .sum();
            assert_eq!(total, g.jp);
        }
    }

    #[test]
    fn jumat_dan_piket() {
        let p = pekan();
        assert_eq!(
            p.hari[4].iter().find(|s| s.mulai == "11.30").unwrap().umum,
            "Salat Jumat"
        );
        assert_eq!(p.asrama.each_ref().map(Vec::len), [23, 21, 12]);
        for h in 0..5 {
            assert_eq!(p.guru.iter().filter(|g| g.piket == Some(h)).count(), 2);
            assert_eq!(p.guru.iter().filter(|g| g.bertugas(h)).count(), 6);
        }
    }

    #[test]
    fn pencarian_dan_rentang() {
        assert!(cocok(4, &pekan().guru[3], "G04 kebudayaan"));
        assert!(cocok(1, &pekan().guru[0], "quran"));
        assert!(!cocok(2, &pekan().guru[1], "g01"));
        let jam = per_hari(0, 11);
        assert_eq!(jam[0].rentang(), "2–3");
        assert_eq!(jam[0].waktu(), "07.40–09.00");
        assert!(cocok(4, &pekan().guru[3], "piket SKI"));
        assert_eq!(
            alamat(0, 0, 2),
            "/kurikulum/jadwal/?hari=senin&kelas=X-1&jp=2#jp-2"
        );
    }
}
