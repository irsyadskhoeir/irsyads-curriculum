//! Dua baris bulan dalam urutan baca. A3 memuat 14 bulan, A4 memuat 7 per lembar.
//! Jika bulan terlalu padat, daftar agendanya diteruskan ke petak berikutnya.
use super::{
    bulan, dalam, nilai, pada, pekan, singkat, warna, Date, Jenis, Kalender, Kegiatan, Kertas, ABU,
    EMAS, GARIS, HARI, LEBAR, PUTIH, SITUS, TINGGI, TINTA,
};
use pdf_writer::Name;
use qrcodegen::{QrCode, QrCodeEcc};

#[derive(Clone, Copy)]
pub(super) struct Kisi {
    pub lebar: f32,
    pub tinggi: f32,
    kolom: usize,
    atas: f32,
    blok: f32,
    sela: f32,
}
pub(super) const A3: Kisi = Kisi {
    lebar: 2. * TINGGI,
    tinggi: LEBAR,
    kolom: 7,
    atas: 87.,
    blok: 302.,
    sela: 14.,
};
pub(super) const A4: Kisi = Kisi {
    lebar: LEBAR,
    tinggi: TINGGI,
    kolom: 4,
    atas: 68.,
    blok: 205.,
    sela: 12.,
};
const BATAS: usize = 16;
const TEPI: f32 = 22.;
const HIJAU: [u8; 3] = [10, 85, 73];

pub(super) struct Petak<'a> {
    pub(super) bulan: Date,
    pub(super) bagian: usize,
    pub(super) acara: Vec<&'a Kegiatan>,
}
pub(super) fn petak<'a>(k: &'a Kalender, daftar: &[Date]) -> Vec<Petak<'a>> {
    let mut hasil = Vec::new();
    for &b in daftar {
        let acara = k
            .kegiatan
            .iter()
            .filter(|e| dalam(e, b))
            .collect::<Vec<_>>();
        if acara.is_empty() {
            hasil.push(Petak {
                bulan: b,
                bagian: 0,
                acara,
            });
        } else {
            hasil.extend(acara.chunks(BATAS).enumerate().map(|(bagian, isi)| Petak {
                bulan: b,
                bagian,
                acara: isi.to_vec(),
            }));
        }
    }
    hasil
}
impl Kisi {
    pub fn kapasitas(self) -> usize {
        if self.poster() {
            14
        } else {
            7
        }
    }
    fn poster(self) -> bool {
        self.kolom == 7
    }
    fn lebar_bulan(self) -> f32 {
        (self.lebar - 2. * TEPI + self.sela) / nilai(self.kolom) - self.sela
    }
}
pub(super) fn keterangan(e: &Kegiatan) -> String {
    if e.jenis == Jenis::Libur && e.catatan.starts_with("Libur nasional") {
        format!("Libur {}", e.judul)
    } else {
        e.judul.clone()
    }
}

impl Kertas {
    pub(super) fn tahunan(&mut self, k: &Kalender, format: Kisi, isi: &[Petak], nomor: usize) {
        self.c
            .save_state()
            .transform([1., 0., 0., 1., 0., format.tinggi - TINGGI]);
        self.kop_tahunan(k, format);
        let lebar = format.lebar_bulan();
        for (i, p) in isi.iter().enumerate() {
            let x = TEPI + nilai(i % format.kolom) * (lebar + format.sela);
            let y = format.atas + nilai(i / format.kolom) * (format.blok + format.sela);
            self.blok_bulan(p, x, y, format);
        }
        if !format.poster() {
            self.catatan_cetak(
                format.lebar - TEPI - lebar,
                format.atas + format.blok + format.sela,
                lebar,
            );
        }
        self.panduan(format);
        self.kaki(k, nomor, format.lebar, format.tinggi, TEPI);
        self.c.restore_state();
    }

    fn kop_tahunan(&mut self, k: &Kalender, format: Kisi) {
        let besar = format.poster();
        let x = format.lebar - TEPI;
        let cy = if besar { 45. } else { 35. };
        let dim = if besar { 66. } else { 49. };
        self.c
            .save_state()
            .transform([dim, 0., 0., dim, TEPI - 0.08 * dim, TINGGI - cy - dim / 2.])
            .x_object(Name(b"ICN"))
            .restore_state();
        let nama = TEPI + dim;
        self.judul(
            nama,
            cy,
            if besar { 17. } else { 12.8 },
            HIJAU,
            "MA Insan Cendekia Nusantara",
        );
        self.teks(
            nama,
            cy + if besar { 17. } else { 13. },
            if besar { 9. } else { 7.6 },
            ABU,
            "P U R W A K A R T A",
        );
        self.judul(
            format.lebar * 0.5 - if besar { 143. } else { 103. },
            cy + if besar { 1. } else { 0. },
            if besar { 31. } else { 22. },
            TINTA,
            "Kalender Akademik",
        );
        self.arab(
            format.lebar * 0.5 - if besar { 46. } else { 35. },
            cy + if besar { 22. } else { 16. },
            100.,
            if besar { 17. } else { 13. },
            HIJAU,
            "التقويم الدراسي",
        );
        let tahun = if besar { 182. } else { 154. };
        let pusat = x - tahun * 0.5;
        self.tengah(
            pusat,
            cy - 3.,
            if besar { 13. } else { 11. },
            HIJAU,
            &format!("Tahun Pelajaran {}", k.tahun),
        );
        self.tengah(
            pusat,
            cy + if besar { 14. } else { 11. },
            if besar { 10. } else { 8.8 },
            ABU,
            &format!("{}  ·  v{}", k.status.label(), k.versi),
        );
        self.kotak(TEPI, format.atas - 10., x - TEPI, 1.5, HIJAU);
        self.kotak(x - tahun, format.atas - 10., tahun, 1.5, EMAS);
    }

    fn panduan(&mut self, format: Kisi) {
        let besar = format.poster();
        let y = format.atas + format.blok * 2. + format.sela + if besar { 12. } else { 7. };
        let x = format.lebar - TEPI;
        let jarak = if besar { 15. } else { 11.8 };
        let ukuran = if besar { 9.6 } else { 8.1 };
        let kiri = TEPI + 10.;
        let tengah = if besar { 446. } else { 322. };
        let kanan = if besar { 836. } else { 603. };
        let baris = y + jarak + 1.;
        self.kotak(TEPI, y, x - TEPI, format.tinggi - 31. - y, [241, 247, 245]);
        self.kotak(TEPI, y, 2.5, format.tinggi - 31. - y, HIJAU);
        self.teks(kiri, baris, ukuran, HIJAU, "PANDUAN KALENDER");
        let mut xx = kiri;
        for j in Jenis::SEMUA {
            self.kotak(xx, baris + jarak - ukuran * 0.77, ukuran, ukuran, warna(j));
            self.teks(xx + ukuran * 1.5, baris + jarak, ukuran, TINTA, j.label());
            xx += ukuran
                * match j {
                    Jenis::Belajar => 10.2,
                    Jenis::Penilaian => 8.3,
                    Jenis::Libur => 6.,
                    Jenis::Kegiatan => 8.,
                };
        }
        self.teks(
            kiri,
            baris + jarak * 2.,
            ukuran,
            TINTA,
            "Dua warna berarti ada dua jenis agenda pada hari yang sama.",
        );
        self.teks(
            kiri,
            baris + jarak * 3.,
            ukuran,
            TINTA,
            "Rentang 02–04 mencakup tanggal 2, 3, dan 4.",
        );
        self.teks(
            kiri,
            baris + jarak * 4.,
            ukuran,
            TINTA,
            "Angka merah tanpa blok warna menandai hari Minggu.",
        );
        self.teks(tengah, baris, ukuran, HIJAU, "SINGKATAN");
        self.teks(
            tengah,
            baris + jarak,
            ukuran,
            TINTA,
            "ASAS   Asesmen Sumatif Akhir Semester",
        );
        self.teks(
            tengah,
            baris + jarak * 2.,
            ukuran,
            TINTA,
            "STS      Sumatif Tengah Semester",
        );
        self.teks(
            tengah,
            baris + jarak * 3.,
            ukuran,
            TINTA,
            "SP        Semester Pendek",
        );
        self.teks(
            tengah,
            baris + jarak * 4.,
            ukuran,
            TINTA,
            "KTI       Karya Tulis Ilmiah",
        );
        self.teks(kanan, baris, ukuran, HIJAU, "JADWAL TERBARU");
        let sisi = if besar { 68. } else { 50. };
        let lebar = x - sisi - kanan - 10.;
        for (i, s) in [
            "Pindai kode QR untuk melihat",
            "rincian agenda dan perubahan",
            "jadwal dari madrasah.",
            "Semua waktu dalam WIB.",
        ]
        .iter()
        .enumerate()
        {
            self.muat(kanan, baris + jarak * nilai(i + 1), lebar, ukuran, TINTA, s);
        }
        self.qr(x - sisi - 3., (y + format.tinggi - 31. - sisi) * 0.5, sisi);
    }

    pub(super) fn qr(&mut self, x: f32, y: f32, w: f32) {
        let kode = QrCode::encode_text(SITUS, QrCodeEcc::Medium).expect("URL kalender tetap");
        let n = kode.size();
        let unit = w / nilai(usize::try_from(n + 8).unwrap());
        self.kotak(x, y, w, w, PUTIH);
        self.tinta(TINTA);
        for i in 0..n {
            for j in 0..n {
                if kode.get_module(i, j) {
                    let jarak = |k| nilai(usize::try_from(k + 4).unwrap()) * unit;
                    self.c
                        .rect(x + jarak(i), TINGGI - y - jarak(j) - unit, unit, unit);
                }
            }
        }
        self.c.fill_nonzero();
    }

    fn catatan_cetak(&mut self, x: f32, y: f32, w: f32) {
        self.kotak(x, y, w, 19., [231, 240, 238]);
        self.tengah(x + w * 0.5, y + 13.5, 10.5, HIJAU, "Catatan");
        for i in 1..=8 {
            self.kotak(x, y + 19. + nilai(i) * 22., w, 0.7, GARIS);
        }
    }

    fn blok_bulan(&mut self, p: &Petak, x: f32, y: f32, format: Kisi) {
        let besar = format.poster();
        let panjang = format.lebar_bulan();
        let w = panjang / 7.;
        let bln = p.bulan;
        let mut nama = bulan(bln);
        if p.bagian > 0 {
            nama.push_str(" · lanjutan");
        }
        let h_judul = if besar { 23. } else { 19. };
        let h_hari = if besar { 15. } else { 12. };
        self.kotak(
            x,
            y,
            panjang,
            h_judul,
            if y > format.atas { HIJAU } else { TINTA },
        );
        self.tengah(
            x + panjang * 0.5,
            y + h_judul * 0.7,
            if besar { 12. } else { 10.6 },
            PUTIH,
            &nama,
        );
        self.kotak(x, y + h_judul, panjang, h_hari, [232, 238, 243]);
        for (i, n) in HARI.iter().enumerate() {
            self.tengah(
                x + w * (nilai(i) + 0.5),
                y + h_judul + h_hari * 0.72,
                if besar { 7.8 } else { 7. },
                if i == 6 { warna(Jenis::Libur) } else { ABU },
                &n[..3],
            );
        }
        let atas = y + h_judul + h_hari;
        let minggu = nilai(pekan(bln).count() / 7);
        let bidang = if besar { 100. } else { 75. };
        let langkah = bidang / minggu;
        let garis = 0.55;
        self.kotak(x, atas, panjang, bidang + garis, [183, 199, 205]);
        for (i, hari) in pekan(bln).enumerate() {
            let kiri = x + w * nilai(i % 7) + garis;
            let baris = atas + nilai(i / 7) * langkah + garis;
            let Some(hari) = hari else {
                self.kotak(kiri, baris, w - garis, langkah - garis, [242, 245, 246]);
                continue;
            };
            let iso = hari.to_string();
            let jenis = Jenis::SEMUA
                .into_iter()
                .filter(|j| p.acara.iter().any(|e| e.jenis == *j && pada(e, &iso)))
                .collect::<Vec<_>>();
            let tinta = if jenis.is_empty() {
                self.kotak(kiri, baris, w - garis, langkah - garis, PUTIH);
                if i % 7 == 6 {
                    warna(Jenis::Libur)
                } else {
                    TINTA
                }
            } else {
                let segmen = (w - garis) / nilai(jenis.len());
                for (ke, j) in jenis.iter().enumerate() {
                    self.kotak(
                        kiri + nilai(ke) * segmen,
                        baris,
                        segmen,
                        langkah - garis,
                        warna(*j),
                    );
                }
                PUTIH
            };
            let ukuran = if besar { 10.7 } else { 9. };
            self.tengah(
                kiri + (w - garis) / 2.,
                baris + langkah * 0.5 + ukuran * 0.34,
                ukuran,
                tinta,
                &hari.day().to_string(),
            );
        }
        let awal = atas + bidang + if besar { 5. } else { 4. };
        self.catatan_bulan(p, x, awal, format, y + format.blok - awal);
    }

    fn catatan_bulan(&mut self, petak: &Petak, x: f32, y: f32, format: Kisi, tinggi: f32) {
        if petak.acara.is_empty() {
            self.teks(x + 4., y + 12., 8.5, ABU, "Belum ada agenda tercatat.");
            return;
        }
        let dua = !format.poster() && petak.acara.len() > 8;
        let n = if dua {
            petak.acara.len().div_ceil(2)
        } else {
            petak.acara.len()
        };
        let lebar = if dua {
            format.lebar_bulan() / 2.
        } else {
            format.lebar_bulan()
        };
        let langkah = (tinggi / nilai(n)).min(if format.poster() { 13. } else { 12. });
        let ukuran = (langkah * 0.8).min(if format.poster() { 9.6 } else { 8.5 });
        let ruang = if format.poster() { 35. } else { 28. };
        for (i, e) in petak.acara.iter().enumerate() {
            let kiri = x + nilai(i / n) * lebar;
            let dasar = y + nilai(i % n) * langkah + ukuran;
            self.muat(
                kiri + 1.,
                dasar,
                ruang - 4.,
                ukuran,
                warna(e.jenis),
                &singkat(e, petak.bulan),
            );
            self.muat(
                kiri + ruang,
                dasar,
                lebar - ruang - 2.,
                ukuran,
                if e.jenis == Jenis::Libur {
                    warna(e.jenis)
                } else {
                    TINTA
                },
                &keterangan(e),
            );
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::{Isi, Kepastian};
    #[test]
    fn empat_belas_bulan_dalam_satu_poster_atau_dua_a4() {
        let mut k = Kalender::baca(include_str!("../../../content/kalender.json")).unwrap();
        k.kegiatan = vec![Kegiatan {
            mulai: "2026-06-30".into(),
            selesai: "2027-07-01".into(),
            judul: "Contoh lintas bulan".into(),
            jenis: Jenis::Kegiatan,
            kepastian: Kepastian::Rencana,
            catatan: String::new(),
        }];
        let daftar = super::super::rentang_bulan(&k);
        let kotak = petak(&k, &daftar);
        assert_eq!(kotak.len(), 14);
        assert_eq!(super::super::jumlah_halaman(&k), (1, 2));
        assert_eq!(singkat(kotak[0].acara[0], daftar[0]), "30");
        assert_eq!(singkat(kotak[13].acara[0], daftar[13]), "01");
    }
    #[test]
    fn agenda_padat_tidak_hilang() {
        let mut k = Kalender::baca(include_str!("../../../content/kalender.json")).unwrap();
        let e = Kegiatan {
            mulai: "2027-01-01".into(),
            selesai: "2027-01-02".into(),
            judul: "Contoh".into(),
            jenis: Jenis::Libur,
            kepastian: Kepastian::Tetap,
            catatan: "Libur nasional.".into(),
        };
        k.kegiatan = vec![e; 17];
        let daftar = super::super::rentang_bulan(&k);
        let kotak = petak(&k, &daftar);
        assert_eq!(kotak.len(), 2);
        assert_eq!(kotak.iter().map(|p| p.acara.len()).sum::<usize>(), 17);
        assert_eq!(keterangan(kotak[0].acara[0]), "Libur Contoh");
    }
}
