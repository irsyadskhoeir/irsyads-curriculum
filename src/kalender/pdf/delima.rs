//! Poster tegak A3 dengan empat belas bulan dan panduan pada petak terakhir.
use super::seni::{Palet, GADING, MADU, MERAH};
use super::tahunan::{keterangan, Petak};
use super::{
    bulan, nilai, pada, pekan, singkat, Jenis, Kalender, Kertas, Warna, HARI, LEBAR, TINGGI,
};

const KIRI: f32 = 219.;
const KOTAK: f32 = 201.;
const BARIS: f32 = 218.;
const BENANG: Warna = [199, 89, 76];
const PUDAR: Warna = [255, 198, 167];

fn tinta(j: Jenis) -> Warna {
    match j {
        Jenis::Belajar => [169, 225, 255],
        Jenis::Penilaian => MADU,
        Jenis::Kegiatan => [168, 244, 206],
        Jenis::Libur => GADING,
    }
}

impl Kertas {
    pub(super) fn delima(&mut self, k: &Kalender, isi: &[Petak], nomor: usize) {
        let tinggi = 2. * TINGGI;
        self.c
            .save_state()
            .transform([1., 0., 0., 1., 0., tinggi - TINGGI]);
        self.kotak(0., 0., LEBAR, tinggi, MERAH);
        self.kotak(0., 0., KIRI - 8., tinggi, [140, 14, 21]);
        self.segel(18., 19., 54.);
        self.teks(79., 44., 19., GADING, "MA ICN");
        self.teks(80., 60., 8.3, MADU, "P U R W A K A R T A");
        self.kotak(26., 92., 153., 0.65, BENANG);
        self.arab(25., 133., 160., 28., MADU, "التقويم الدراسي");
        self.judul(23., 181., 33., GADING, "Kalender");
        self.judul(23., 218., 33., GADING, "Akademik");
        self.teks(26., 269., 8.5, PUDAR, "T A H U N   P E L A J A R A N");
        let (awal, akhir) = k.tahun.split_once('/').unwrap_or((&k.tahun, ""));
        self.muat(18., 338., 176., 71., GADING, awal);
        self.kotak(24., 352., 161., 1., MADU);
        self.muat(18., 419., 176., 71., GADING, akhir);
        self.muat(25., 462., 165., 10., GADING, k.status.label());
        self.muat(25., 479., 160., 9., PUDAR, &format!("Versi {}", k.versi));
        self.c
            .save_state()
            .rect(0., TINGGI - 1108., KIRI - 8., 605.)
            .clip_nonzero()
            .end_path();
        self.gerbang(0., 547., 1., Palet::DELIMA);
        self.c.restore_state();
        self.kotak(0., 983., 211., 126., GADING);
        self.judul(22., 1020., 18., MERAH, "MA Insan Cendekia");
        self.judul(22., 1043., 18., MERAH, "Nusantara");
        self.teks(23., 1074., 8.5, MERAH, "P U R W A K A R T A");
        for kolom in 1..3 {
            self.kotak(KIRI + KOTAK * nilai(kolom), 24., 0.55, 1073., BENANG);
        }
        for baris in 1..5 {
            self.kotak(KIRI, 18. + BARIS * nilai(baris), 3. * KOTAK, 0.55, BENANG);
        }
        for (i, p) in isi.iter().enumerate() {
            let x = KIRI + nilai(i % 3) * KOTAK + 9.;
            let y = 18. + nilai(i / 3) * BARIS;
            self.bulan_delima(x, y, p);
        }
        self.petunjuk_delima(KIRI + 2. * KOTAK + 11., 18. + 4. * BARIS);
        self.kotak(0., 1109., LEBAR, tinggi - 1109., Palet::DELIMA.gelap);
        self.qr(24., 1120., 53.);
        self.teks(90., 1138., 11., GADING, "Kalender daring");
        self.teks(
            90.,
            1156.,
            8.8,
            PUDAR,
            "Pindai untuk membuka rincian agenda.",
        );
        self.muat(320., 1138., 360., 9., GADING, &k.sumber);
        self.teks(320., 1156., 9., PUDAR, "Mitra digital  ·  irsyads.com");
        self.teks(
            LEBAR - 218.,
            1169.,
            8.,
            GADING,
            "curriculum.irsyads.com/kurikulum/kalender/",
        );
        self.teks(791., 1138., 9.3, GADING, &format!("{nomor:02}"));
        self.c.restore_state();
    }

    fn bulan_delima(&mut self, x: f32, y: f32, petak: &Petak) {
        let bln = petak.bulan;
        let label = if petak.bagian == 0 {
            bulan(bln)
        } else {
            format!("{} · lanjutan", bulan(bln))
        };
        self.teks(
            x + 1.,
            y + 20.,
            12.,
            MADU,
            &format!("{:02}", u8::from(bln.month())),
        );
        self.muat(x + 26., y + 20., 155., 11.5, GADING, &label.to_uppercase());
        let lebar = KOTAK - 18.;
        let sel = lebar / 7.;
        for (i, nama) in HARI.iter().enumerate() {
            self.tengah(x + (nilai(i) + 0.5) * sel, y + 36., 7., PUDAR, &nama[..3]);
        }
        let langkah = 84. / nilai(pekan(bln).count() / 7);
        for (i, d) in pekan(bln).enumerate() {
            let Some(d) = d else { continue };
            let tengah = x + (nilai(i % 7) + 0.5) * sel;
            let dasar = y + 40. + nilai(i / 7) * langkah + langkah * 0.5;
            let tanggal = d.to_string();
            let punya = |j| {
                petak
                    .acara
                    .iter()
                    .any(|e| e.jenis == j && pada(e, &tanggal))
            };
            let libur = punya(Jenis::Libur);
            if libur {
                self.bulat(tengah, dasar, 6.65, GADING);
            }
            let warna = if libur {
                MERAH
            } else if i % 7 == 6 {
                PUDAR
            } else {
                GADING
            };
            self.tengah(tengah, dasar + 3.2, 9.5, warna, &d.day().to_string());
            let mut posisi = tengah + 8.5;
            for j in [Jenis::Belajar, Jenis::Penilaian, Jenis::Kegiatan] {
                if punya(j) {
                    self.bulat(posisi, dasar - 3.5, 1.72, tinta(j));
                    posisi += 3.55;
                }
            }
        }
        self.kotak(x + 1., y + 126., lebar - 2., 0.45, BENANG);
        let dua = petak.acara.len() > 7;
        let n = if dua {
            petak.acara.len().div_ceil(2)
        } else {
            petak.acara.len()
        };
        let kolom = if dua { lebar / 2. } else { lebar };
        for (i, e) in petak.acara.iter().enumerate() {
            let kiri = x + nilai(i / n) * kolom;
            let bawah = y + 138. + nilai(i % n) * 10.45;
            let ukuran = if dua { 7.65 } else { 8.35 };
            let warna = tinta(e.jenis);
            self.bulat(kiri + 2.3, bawah - 2.5, 1.7, warna);
            self.muat(kiri + 6.5, bawah, 22., ukuran, warna, &singkat(e, bln));
            self.muat(
                kiri + 31.,
                bawah,
                kolom - 32.,
                ukuran,
                GADING,
                &keterangan(e),
            );
        }
        if n == 0 {
            self.teks(x + 2., y + 140., 8., PUDAR, "Belum ada agenda tercatat.");
        }
    }

    fn petunjuk_delima(&mut self, x: f32, y: f32) {
        self.judul(x, y + 24., 15., GADING, "Panduan kalender");
        for (i, j) in Jenis::SEMUA.into_iter().enumerate() {
            let tengah = y + 44. + nilai(i / 2) * 17.;
            let kiri = x + nilai(i % 2) * 94.;
            self.bulat(
                kiri + 4.,
                tengah,
                if j == Jenis::Libur { 4. } else { 2.4 },
                tinta(j),
            );
            self.teks(kiri + 14., tengah + 3., 9., GADING, j.label());
        }
        self.kotak(x, y + 77., 174., 0.5, BENANG);
        for (i, teks) in [
            "Lingkaran krem menandai libur.",
            "Titik warna menunjukkan jenis agenda.",
            "02–04 berarti tanggal 2 sampai 4.",
            "ASAS   Asesmen Sumatif Akhir Semester",
            "STS      Sumatif Tengah Semester",
            "SP        Semester Pendek",
            "KTI       Karya Tulis Ilmiah",
        ]
        .iter()
        .enumerate()
        {
            let ekstra = if i < 3 { 0. } else { 9. };
            self.muat(
                x,
                y + 94. + nilai(i) * 14.5 + ekstra,
                176.,
                8.7,
                GADING,
                teks,
            );
        }
    }
}
