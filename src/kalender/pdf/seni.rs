//! Ilustrasi vektor geometri, gerbang madrasah, dan kaligrafi yang dibentuk dari kanan.
use super::{Kertas, Warna, TINGGI};
use pdf_writer::{Name, TextStr};
use rustybuzz::{Direction, Face, UnicodeBuffer};

pub(super) const MERAH: Warna = [151, 17, 20];
pub(super) const GADING: Warna = [255, 241, 214];
pub(super) const MADU: Warna = [255, 196, 108];

#[derive(Clone, Copy)]
pub(super) struct Palet {
    pub dasar: Warna,
    pub gelap: Warna,
    pub sisi: Warna,
    pub cahaya: Warna,
}
impl Palet {
    pub const DELIMA: Self = Self {
        dasar: MERAH,
        gelap: [74, 11, 19],
        sisi: [198, 62, 40],
        cahaya: MADU,
    };
    pub const LAUT: Self = Self {
        dasar: [17, 60, 100],
        gelap: [9, 31, 60],
        sisi: [33, 105, 144],
        cahaya: [255, 205, 106],
    };
    pub const ZAMRUD: Self = Self {
        dasar: [8, 87, 77],
        gelap: [6, 49, 54],
        sisi: [33, 134, 114],
        cahaya: [250, 195, 119],
    };
}

/// Angka tetap dibaca dari kiri. Rustybuzz tidak menerapkan bidi, sehingga deret angka
/// dibalik dahulu sebelum seluruh baris disusun dari kanan.
fn susun(teks: &str) -> String {
    let mut hasil = String::with_capacity(teks.len());
    let mut angka = Vec::new();
    for c in teks.chars() {
        if c.is_numeric() {
            angka.push(c);
        } else {
            hasil.extend(angka.drain(..).rev());
            hasil.push(c);
        }
    }
    hasil.extend(angka.drain(..).rev());
    hasil
}

impl Kertas {
    /// Amiri menggunakan bentuk huruf kontekstual. Posisi dan urutan glif dari Rustybuzz.
    pub(super) fn arab(&mut self, x: f32, y: f32, max: f32, ukuran: f32, tinta: Warna, teks: &str) {
        let font = Face::from_slice(self.amiri.bytes, 0).expect("Font Amiri");
        let mut masukan = UnicodeBuffer::new();
        let baris = susun(teks);
        masukan.push_str(&baris);
        masukan.set_direction(Direction::RightToLeft);
        masukan.guess_segment_properties();
        let hasil = rustybuzz::shape(&font, &[], masukan);
        let satuan = f32::from(self.amiri.font.units_per_em());
        let titik = |n| f32::from(i16::try_from(n).expect("Metrik glif Amiri"));
        let panjang: f32 = hasil
            .glyph_positions()
            .iter()
            .map(|p| titik(p.x_advance))
            .sum();
        let skala = (ukuran / satuan).min(max / panjang.max(1.));
        let mut pena = x;
        self.tinta(tinta);
        self.c
            .begin_marked_content_with_properties(Name(b"Span"))
            .properties()
            .actual_text(TextStr(teks));
        self.c.begin_text().set_font(Name(b"Amiri"), skala * satuan);
        for (glif, pos) in hasil.glyph_infos().iter().zip(hasil.glyph_positions()) {
            let id = u16::try_from(glif.glyph_id).unwrap();
            let huruf = baris[glif.cluster as usize..].chars().next().unwrap_or(' ');
            self.amiri.glyph.insert(id, huruf);
            self.c
                .set_text_matrix([
                    1.,
                    0.,
                    0.,
                    1.,
                    pena + titik(pos.x_offset) * skala,
                    TINGGI - y + titik(pos.y_offset) * skala,
                ])
                .show(pdf_writer::Str(&id.to_be_bytes()));
            pena += titik(pos.x_advance) * skala;
        }
        self.c.end_text().end_marked_content();
    }

    pub(super) fn segel(&mut self, x: f32, y: f32, s: f32) {
        self.c
            .save_state()
            .transform([s, 0., 0., s, x, TINGGI - y - s]);
        self.c.move_to(0.50, 0.07);
        for (a, b) in [
            (0.64, 0.21),
            (0.79, 0.21),
            (0.79, 0.36),
            (0.93, 0.50),
            (0.79, 0.64),
            (0.79, 0.79),
            (0.64, 0.79),
            (0.50, 0.93),
            (0.36, 0.79),
            (0.21, 0.79),
            (0.21, 0.64),
            (0.07, 0.50),
            (0.21, 0.36),
            (0.21, 0.21),
            (0.36, 0.21),
        ] {
            self.c.line_to(a, b);
        }
        self.c
            .close_path()
            .clip_nonzero()
            .end_path()
            .x_object(Name(b"ICN"))
            .restore_state();
    }

    pub(super) fn bulat(&mut self, x: f32, y: f32, r: f32, warna: Warna) {
        let h = r * 0.552_284_8;
        let yy = TINGGI - y;
        self.tinta(warna);
        self.c
            .move_to(x + r, yy)
            .cubic_to(x + r, yy + h, x + h, yy + r, x, yy + r)
            .cubic_to(x - h, yy + r, x - r, yy + h, x - r, yy)
            .cubic_to(x - r, yy - h, x - h, yy - r, x, yy - r)
            .cubic_to(x + h, yy - r, x + r, yy - h, x + r, yy)
            .fill_nonzero();
    }
    fn bidang(&mut self, warna: Warna, titik: &[(f32, f32)]) {
        self.tinta(warna);
        self.c.move_to(titik[0].0, TINGGI - titik[0].1);
        for &(x, y) in &titik[1..] {
            self.c.line_to(x, TINGGI - y);
        }
        self.c.close_path().fill_nonzero();
    }
    pub(super) fn bintang(&mut self, x: f32, y: f32, r: f32, tinta: Warna) {
        let d = r * 0.22;
        self.bidang(
            tinta,
            &[
                (x, y - r),
                (x + d, y - d),
                (x + r, y),
                (x + d, y + d),
                (x, y + r),
                (x - d, y + d),
                (x - r, y),
                (x - d, y - d),
            ],
        );
    }
    fn kubah(&mut self, x: f32, y: f32, r: f32, p: Palet) {
        self.kotak(x - 0.65, y - 1.62 * r, 1.3, r * 0.6, p.gelap);
        self.bulat(x, y - 1.62 * r, r * 0.13, p.gelap);
        self.bulat(x + r * 0.05, y - 1.68 * r, r * 0.12, GADING);
        for (arah, warna) in [
            (1., p.sisi),
            (-1., p.gelap),
            (0.53, p.dasar),
            (-0.4, p.dasar),
        ] {
            let lebar = arah * r;
            self.tinta(warna);
            self.c
                .move_to(x, TINGGI - y + r * 1.36)
                .cubic_to(
                    x + lebar * 0.3,
                    TINGGI - y + r * 0.91,
                    x + lebar * 1.14,
                    TINGGI - y + r * 0.78,
                    x + lebar,
                    TINGGI - y,
                )
                .line_to(x, TINGGI - y)
                .close_path()
                .fill_nonzero();
        }
        self.kotak(x - r - 1., y, r * 2. + 2., 2.2, p.cahaya);
    }
    fn pintu(&mut self, x: f32, y: f32, r: f32, h: f32, tinta: Warna) {
        self.tinta(tinta);
        let yy = TINGGI - y;
        self.c
            .move_to(x - r, yy - h)
            .line_to(x - r, yy - r)
            .cubic_to(x - r, yy - r * 0.5, x - r * 0.6, yy - r * 0.33, x, yy)
            .cubic_to(
                x + r * 0.6,
                yy - r * 0.33,
                x + r,
                yy - r * 0.5,
                x + r,
                yy - r,
            )
            .line_to(x + r, yy - h)
            .close_path()
            .fill_nonzero();
    }
    fn kucing(&mut self) {
        self.c.save_state().transform([1., 0., 0., -1., 0., TINGGI]);
        self.tinta([24, 20, 26]);
        self.c
            .move_to(109., 182.)
            .cubic_to(101., 181., 101., 172., 104., 163.)
            .cubic_to(108., 151., 117., 146., 117., 134.)
            .line_to(113., 125.)
            .line_to(120., 129.)
            .line_to(128., 128.)
            .line_to(132., 123.)
            .line_to(133., 132.)
            .line_to(138., 136.)
            .line_to(136., 140.)
            .line_to(130., 142.)
            .cubic_to(129., 151., 134., 154., 130., 165.)
            .line_to(128., 179.)
            .line_to(134., 182.)
            .close_path()
            .fill_nonzero();
        self.c
            .move_to(111., 179.)
            .cubic_to(84., 183., 100., 206., 83., 225.)
            .cubic_to(102., 216., 92., 189., 114., 182.)
            .close_path()
            .fill_nonzero();
        self.tinta(GADING);
        self.c
            .move_to(136., 140.)
            .line_to(130., 142.)
            .line_to(126., 150.)
            .line_to(123., 142.)
            .line_to(128., 141.)
            .line_to(131., 136.)
            .line_to(137., 136.)
            .fill_nonzero();
        self.c.restore_state();
        self.bulat(130., 133., 0.96, MADU);
    }

    fn lentera(&mut self, p: Palet) {
        self.kotak(116., 96., 1.1, 30., p.gelap);
        self.bulat(116.5, 95., 3.2, p.gelap);
        self.bulat(116.5, 126., 3.6, p.gelap);
        self.bidang(
            p.gelap,
            &[
                (99., 141.),
                (116.5, 127.),
                (134., 141.),
                (132., 146.),
                (130., 175.),
                (134., 182.),
                (99., 182.),
                (103., 175.),
                (101., 146.),
            ],
        );
        self.bidang(
            p.cahaya,
            &[(104., 146.), (129., 146.), (127., 173.), (106., 173.)],
        );
        self.kotak(110., 146., 1.7, 27., p.sisi);
        self.kotak(121., 146., 1.7, 27., p.sisi);
        self.bintang(116.5, 159., 8., GADING);
        self.kotak(101., 142., 31., 1., p.cahaya);
        self.kotak(104., 177., 25., 1., p.cahaya);
        self.bintang(137., 123., 5., p.dasar);
        self.bintang(94., 142., 3.8, p.dasar);
    }

    fn buku(&mut self, p: Palet) {
        for (i, kiri) in [95., 101., 97.].into_iter().enumerate() {
            let atas = 173. - super::nilai(i) * 10.;
            self.kotak(kiri, atas, 39., 9.8, p.gelap);
            self.kotak(kiri + 4., atas + 1.4, 35., 6.5, p.cahaya);
            self.kotak(kiri + 4., atas + 3.9, 33., 0.8, GADING);
        }
        self.bidang(
            p.gelap,
            &[
                (117., 151.),
                (129., 108.),
                (139., 92.),
                (138., 111.),
                (131., 113.),
                (137., 115.),
                (131., 125.),
                (123., 126.),
                (130., 128.),
            ],
        );
        self.kotak(111., 143., 12., 10., p.dasar);
        self.kotak(112., 140., 10., 2., p.sisi);
        self.bintang(109., 118., 6., p.sisi);
        self.bintang(146., 130., 3., p.sisi);
    }

    /// Bidang gambar 220 × 440 poin untuk poster dan halaman bulanan.
    pub(super) fn gerbang(&mut self, x: f32, y: f32, skala: f32, p: Palet) {
        self.c
            .save_state()
            .transform([skala, 0., 0., skala, x, TINGGI - y - TINGGI * skala]);
        self.bulat(104., 164., 95., GADING);
        self.bulat(104., 164., 88., p.cahaya);
        self.bulat(104., 164., 87.4, GADING);
        for (px, py, r) in [
            (37., 55., 7.),
            (153., 34., 4.),
            (187., 89., 7.),
            (93., 26., 2.5),
            (68., 80., 3.),
            (21., 111., 2.),
        ] {
            self.bintang(px, py, r, p.cahaya);
        }
        for (px, py) in [(72., 109.), (86., 104.), (81., 116.)] {
            self.bidang(
                p.gelap,
                &[
                    (px - 6., py - 2.),
                    (px, py),
                    (px + 6., py - 4.),
                    (px, py + 2.),
                ],
            );
        }
        self.kubah(51., 179., 25., p);
        self.kotak(24., 181., 53., 80., p.gelap);
        self.kotak(164., 129., 10., 120., p.sisi);
        self.kotak(168., 129., 6., 120., p.dasar);
        self.kotak(161., 140., 16., 4., p.gelap);
        self.kubah(169., 129., 7.5, p);
        self.kotak(0., 210., 211., 225., p.gelap);
        self.bidang(p.dasar, &[(0., 156.), (96., 189.), (96., 435.), (0., 435.)]);
        self.bidang(
            p.sisi,
            &[
                (96., 182.),
                (142., 182.),
                (213., 201.),
                (213., 341.),
                (96., 319.),
            ],
        );
        self.kotak(96., 182., 46., 145., [242, 196, 150]);
        self.kotak(96., 182., 6., 145., GADING);
        if p.dasar == Palet::ZAMRUD.dasar {
            self.lentera(p);
        } else if p.dasar == Palet::LAUT.dasar {
            self.buku(p);
        } else {
            self.kucing();
        }
        self.pintu(119., 224., 13., 96., p.gelap);
        self.pintu(122., 229., 10., 94., [32, 22, 27]);
        for i in 0..3 {
            self.pintu(
                157. + super::nilai(i) * 20.,
                219. + super::nilai(i) * 5.,
                6.5,
                96.,
                p.gelap,
            );
        }
        self.bidang(p.gelap, &[(0., 245.), (96., 189.), (96., 435.), (0., 435.)]);
        for i in 0..13 {
            let langkah = super::nilai(i);
            let kiri = 143. - langkah * 11.;
            let atas = 303. + langkah * 10.;
            self.kotak(kiri, atas, 210. - kiri, 437. - atas, GADING);
            self.kotak(kiri - 30., atas, 30., 10., p.sisi);
            self.kotak(kiri - 30., atas, 30., 2., p.cahaya);
        }
        self.c.restore_state();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tahun_hijriah_tidak_terbalik() {
        assert_eq!(susun("التقويم الدراسي"), "التقويم الدراسي");
        let asli = "ذو الحجة ١٤٤٧ هـ – محرم ١٤٤٨ هـ";
        let baris = susun(asli);
        assert_eq!(susun(&baris), asli);
        // Urutan glif di halaman, dari kiri ke kanan.
        let font = Face::from_slice(include_bytes!("../../../assets/fonts/amiri.ttf"), 0).unwrap();
        let mut masukan = UnicodeBuffer::new();
        masukan.push_str(&baris);
        masukan.set_direction(Direction::RightToLeft);
        masukan.guess_segment_properties();
        let angka: String = rustybuzz::shape(&font, &[], masukan)
            .glyph_infos()
            .iter()
            .filter_map(|g| baris[g.cluster as usize..].chars().next())
            .filter(|c| c.is_numeric())
            .collect();
        assert_eq!(angka, "١٤٤٨١٤٤٧");
    }
}
