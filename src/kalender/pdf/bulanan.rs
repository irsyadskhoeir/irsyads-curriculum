//! Kalender dinding A4. Tanggal Masehi memegang jadwal, Hijriah sebagai pendamping.
use super::seni::{Palet, GADING};
use super::tahunan::keterangan;
use super::{
    bulan, nilai, pada, pekan, singkat, warna, Date, Jenis, Kalender, Kegiatan, Kertas, ABU, GARIS,
    HARI, LEBAR, TINGGI, TINTA,
};
use crate::kalender::hijriah;

const TEPI: f32 = 26.;
const RUANG: f32 = TINGGI - 2. * TEPI;
const SEL: f32 = RUANG / 7.;

impl Kertas {
    pub(super) fn dinding(&mut self, k: &Kalender, b: Date, acara: &[&Kegiatan], nomor: usize) {
        let p = match u8::from(b.month()) % 3 {
            1 => Palet::LAUT,
            2 => Palet::ZAMRUD,
            _ => Palet::DELIMA,
        };
        self.c
            .save_state()
            .transform([1., 0., 0., 1., 0., LEBAR - TINGGI]);
        self.sampul_bulan(k, b, p);
        self.hari_bulan(b, acara, p);
        self.daftar_bulan(b, acara, p);
        self.kotak(TEPI, 748., RUANG, 0.7, GARIS);
        self.qr(TEPI, 754., 49.);
        self.teks(
            84.,
            771.,
            9.3,
            p.dasar,
            "Pindai untuk membuka rincian dan perubahan jadwal.",
        );
        self.teks(
            84.,
            786.,
            8.4,
            ABU,
            "Tanggal Hijriah mengikuti Ummulqura. Penetapan di Indonesia dapat berbeda.",
        );
        self.muat(421., 771., 144., 8.8, p.dasar, k.status.label());
        self.muat(
            421.,
            786.,
            144.,
            8.3,
            ABU,
            &format!("Tahun pelajaran {}  ·  v{}", k.tahun, k.versi),
        );
        self.kotak(TEPI, 807., RUANG, 0.7, GARIS);
        self.kaki(k, nomor, TINGGI, LEBAR, TEPI);
        self.c.restore_state();
    }
    fn sampul_bulan(&mut self, k: &Kalender, b: Date, p: Palet) {
        self.c
            .save_state()
            .rect(0., TINGGI - 182., TINGGI, 182.)
            .clip_nonzero()
            .end_path();
        self.kotak(0., 0., TINGGI, 182., p.dasar);
        self.gerbang(326., -77., 1.28, p);

        for (x, y, s) in [
            (273., 123., 4.),
            (304., 47., 7.),
            (331., 84., 3.),
            (552., 19., 5.),
            (311., 151., 2.),
        ] {
            self.bintang(x, y, s, p.cahaya);
        }
        self.segel(20., 13., 54.);
        self.teks(79., 35., 12., GADING, "MA Insan Cendekia Nusantara");
        self.teks(79., 52., 8., p.cahaya, "P U R W A K A R T A");
        self.arab(27., 90., 238., 24., p.cahaya, "التقويم الدراسي");
        self.judul(24., 137., 33., GADING, "Kalender Akademik");
        self.muat(
            27.,
            161.,
            250.,
            9.5,
            GADING,
            &format!("T A H U N   P E L A J A R A N    {}", k.tahun),
        );
        self.c.restore_state();
        self.kotak(0., 182., TINGGI, 3., p.cahaya);
        self.judul(24., 222., 25., p.dasar, &bulan(b));
        if let Some((latin, arab)) = hijriah::periode(b) {
            self.muat(307., 207., 261., 10., p.dasar, &latin);
            self.arab(307., 229., 261., 17., p.gelap, &arab);
        }
        self.kotak(TEPI, 241., RUANG, 1., p.dasar);
    }
    fn hari_bulan(&mut self, b: Date, acara: &[&Kegiatan], p: Palet) {
        for (i, nama) in HARI.iter().enumerate() {
            self.tengah(
                TEPI + (nilai(i) + 0.5) * SEL,
                259.,
                9.,
                if i == 6 { warna(Jenis::Libur) } else { p.gelap },
                &nama.to_uppercase(),
            );
        }
        let langkah = 246. / nilai(pekan(b).count() / 7);
        for (i, d) in pekan(b).enumerate() {
            let atas = 267. + nilai(i / 7) * langkah;
            if i % 7 == 0 {
                self.kotak(TEPI, atas, RUANG, 0.55, GARIS);
            }
            let Some(d) = d else { continue };
            let tengah = TEPI + (nilai(i % 7) + 0.5) * SEL;
            let hari = d.to_string();
            let daftar = acara.iter().filter(|e| pada(e, &hari)).collect::<Vec<_>>();
            let merah = i % 7 == 6 || daftar.iter().any(|e| e.jenis == Jenis::Libur);
            let dasar = atas + langkah * 0.55;
            self.tengah(
                tengah - 3.,
                dasar,
                17.8,
                if merah { warna(Jenis::Libur) } else { TINTA },
                &d.day().to_string(),
            );
            if let Some(h) = hijriah::tanggal(d) {
                self.teks(
                    tengah + 11.,
                    dasar - 6.5,
                    8.2,
                    warna(Jenis::Kegiatan),
                    &h.day().to_string(),
                );
            }
            let n = daftar.len();
            for (j, e) in daftar.iter().enumerate() {
                self.bulat(
                    tengah + nilai(j) * 7. - (nilai(n) - 1.) * 3.5,
                    dasar + 8.,
                    2.2,
                    warna(e.jenis),
                );
            }
        }
        self.kotak(TEPI, 513., RUANG, 0.8, p.dasar);
    }

    fn daftar_bulan(&mut self, b: Date, acara: &[&Kegiatan], p: Palet) {
        self.judul(TEPI, 537., 15., p.dasar, "Agenda bulan ini");
        let mut x = 221.;
        for jenis in Jenis::SEMUA {
            self.bulat(x, 531., 3., warna(jenis));
            self.teks(x + 8., 534., 8.5, ABU, jenis.label());
            x += match jenis {
                Jenis::Belajar => 101.,
                Jenis::Penilaian => 88.,
                Jenis::Kegiatan => 74.,
                Jenis::Libur => 64.,
            };
        }
        if acara.is_empty() {
            self.teks(TEPI, 568., 10., ABU, "Belum ada agenda tercatat.");
        }
        let n = acara.len().div_ceil(2);
        for (i, e) in acara.iter().enumerate() {
            let kiri = TEPI + nilai(i / n) * 280.;
            let dasar = 562. + nilai(i % n) * 21.;
            self.teks(kiri, dasar, 9.3, warna(e.jenis), &singkat(e, b));
            self.muat(
                kiri + 38.,
                dasar,
                123.,
                10.,
                if e.jenis == Jenis::Libur {
                    warna(e.jenis)
                } else {
                    TINTA
                },
                &keterangan(e),
            );
            self.muat(kiri + 166., dasar, 93., 8., ABU, e.kepastian.label());
            self.kotak(kiri, dasar + 6., 260., 0.45, GARIS);
        }
        self.teks(TEPI,738.,8.3,ABU,"Angka kecil hijau menunjukkan tanggal Hijriah. Rentang 02–04 mencakup tanggal 2, 3, dan 4.");
    }
}
