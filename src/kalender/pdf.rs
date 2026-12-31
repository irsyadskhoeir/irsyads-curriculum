//! PDF A4 vektor. Satu salinan font dan lambang untuk semua halaman.
//! Hanya data publik dari kalender yang sedang dibaca pengunjung.
use super::{
    bulan, dalam, pada, pekan, rentang_bulan, singkat, Date, Jenis, Kalender, Kegiatan, HARI,
};
use pdf_writer::{
    types::{
        ActionType, AnnotationType, CidFontType, FontFlags, Predictor, SystemInfo, UnicodeCmap,
    },
    Content, Filter, Finish, Name, Pdf, Rect, Ref, Str, TextStr,
};
use std::collections::BTreeMap;
use ttf_parser::{Face, GlyphId};

#[derive(Clone, Copy)]
pub(super) enum Pilihan {
    Lengkap,
    Bulan(Date),
    Poster,
}

type Warna = [u8; 3];
const TINTA: Warna = [13, 34, 60];
const ABU: Warna = [71, 91, 111];
const GARIS: Warna = [217, 224, 229];
const PASIR: Warna = [252, 246, 232];
const EMAS: Warna = [244, 197, 115];
const PUTIH: Warna = [255, 255, 255];
const LEBAR: f32 = 841.89;
const TINGGI: f32 = 595.28;
const TEPI: f32 = 28.;
const SANS: Name = Name(b"Jakarta");
const SERIF: Name = Name(b"Playfair");

fn warna(j: Jenis) -> Warna {
    match j {
        Jenis::Belajar => [28, 94, 161],
        Jenis::Penilaian => [117, 69, 166],
        Jenis::Kegiatan => [13, 114, 94],
        Jenis::Libur => [175, 51, 49],
    }
}
fn pucat(j: Jenis) -> Warna {
    match j {
        Jenis::Belajar => [228, 239, 252],
        Jenis::Penilaian => [241, 232, 253],
        Jenis::Kegiatan => [224, 244, 237],
        Jenis::Libur => [253, 232, 228],
    }
}

struct Huruf {
    id: Ref,
    font: Face<'static>,
    bytes: &'static [u8],
    glyph: BTreeMap<u16, char>,
}
impl Huruf {
    fn baru(id: Ref, bytes: &'static [u8]) -> Self {
        Self {
            id,
            font: Face::parse(bytes, 0).expect("TTF dari aset situs"),
            bytes,
            glyph: BTreeMap::new(),
        }
    }
    fn simpan(&self, pdf: &mut Pdf, nama: Name, nomor: &mut Ref) {
        let cid = nomor.bump();
        let desc = nomor.bump();
        let file = nomor.bump();
        let peta = nomor.bump();
        let info = SystemInfo {
            registry: Str(b"Adobe"),
            ordering: Str(b"Identity"),
            supplement: 0,
        };
        pdf.type0_font(self.id)
            .base_font(nama)
            .encoding_predefined(Name(b"Identity-H"))
            .descendant_font(cid)
            .to_unicode(peta);
        let mut map = UnicodeCmap::new(Name(b"MAICN-UTF16"), info);
        let mut anak = pdf.cid_font(cid);
        anak.subtype(CidFontType::Type2)
            .base_font(nama)
            .system_info(info)
            .font_descriptor(desc)
            .cid_to_gid_map_predefined(Name(b"Identity"));
        let ukuran = 1000. / f32::from(self.font.units_per_em());
        let mut lebar = anak.widths();
        for (&id, &ch) in &self.glyph {
            map.pair(id, ch);
            lebar.same(
                id,
                id,
                ukuran * f32::from(self.font.glyph_hor_advance(GlyphId(id)).unwrap_or(0)),
            );
        }
        lebar.finish();
        anak.finish();
        pdf.stream(peta, &map.finish());
        let r = self.font.global_bounding_box();
        let pt = |n: i16| f32::from(n) * ukuran;
        pdf.font_descriptor(desc)
            .name(nama)
            .flags(FontFlags::SYMBOLIC)
            .bbox(Rect::new(
                pt(r.x_min),
                pt(r.y_min),
                pt(r.x_max),
                pt(r.y_max),
            ))
            .italic_angle(0.)
            .ascent(pt(self.font.ascender()))
            .descent(pt(self.font.descender()))
            .cap_height(pt(self
                .font
                .capital_height()
                .unwrap_or(self.font.ascender())))
            .stem_v(90.)
            .font_file2(file);
        pdf.stream(file, self.bytes)
            .pair(Name(b"Length1"), i32::try_from(self.bytes.len()).unwrap());
    }
}

// IDAT pada PNG lambang sekolah sudah dikompresi dengan prediktor PNG RGB 8-bit.
fn lambang(pdf: &mut Pdf, id: Ref) {
    let png = include_bytes!("../../assets/seni/icn.png");
    assert_eq!(&png[24..29], &[8, 2, 0, 0, 0]);
    let int = |pos| i32::from_be_bytes(png[pos..pos + 4].try_into().unwrap());
    let mut pos = 8;
    let mut data = Vec::new();
    while pos + 12 <= png.len() {
        let n = usize::try_from(int(pos)).unwrap();
        if &png[pos + 4..pos + 8] == b"IDAT" {
            data.extend_from_slice(&png[pos + 8..pos + 8 + n]);
        }
        pos += n + 12;
    }
    let mut img = pdf.image_xobject(id, &data);
    img.width(int(16))
        .height(int(20))
        .bits_per_component(8)
        .color_space()
        .device_rgb();
    img.filter(Filter::FlateDecode);
    img.decode_parms()
        .predictor(Predictor::PngOptimum)
        .colors(3)
        .columns(int(16))
        .bits_per_component(8);
}

// Lambang pena resmi terdiri dari kurva Bézier absolut dan ruas garis.
fn pena(c: &mut Content) {
    c.save_state()
        .transform([0.054, 0., 0., -0.054, 711., TINGGI - 28.]);
    for p in include_str!("../../assets/seni/pena.svg")
        .split(" d=\"")
        .skip(1)
    {
        let mut token = p
            .split('"')
            .next()
            .unwrap()
            .split_ascii_whitespace()
            .peekable();
        while let Some(&next) = token.peek() {
            let op = if next.starts_with(|ch: char| ch.is_ascii_alphabetic()) {
                token.next().unwrap()
            } else {
                "L"
            };
            let mut v = || token.next().unwrap().parse::<f32>().unwrap();
            match op {
                "M" => c.move_to(v(), v()),
                "L" => c.line_to(v(), v()),
                "C" => c.cubic_to(v(), v(), v(), v(), v(), v()),
                _ => unreachable!("Periksa ulang path pena.svg"),
            };
        }
        c.fill_even_odd();
    }
    c.restore_state();
}

struct Kertas {
    c: Content,
    sans: Huruf,
    serif: Huruf,
}
impl Kertas {
    fn tinta(&mut self, rgb: Warna) {
        let [r, g, b] = rgb.map(|v| f32::from(v) / 255.);
        self.c.set_fill_rgb(r, g, b);
    }
    fn kotak(&mut self, x: f32, y: f32, w: f32, h: f32, rgb: Warna) {
        self.tinta(rgb);
        self.c.rect(x, TINGGI - y - h, w, h).fill_nonzero();
    }
    fn teks(&mut self, x: f32, y: f32, size: f32, rgb: Warna, s: &str) {
        self.tulis((x, y), size, rgb, s, SANS, None);
    }
    fn muat(&mut self, x: f32, y: f32, w: f32, size: f32, rgb: Warna, s: &str) {
        self.tulis((x, y), size, rgb, s, SANS, Some(w));
    }
    fn judul(&mut self, x: f32, y: f32, size: f32, rgb: Warna, s: &str) {
        self.tulis((x, y), size, rgb, s, SERIF, None);
    }
    fn tulis(
        &mut self,
        (x, y): (f32, f32),
        size: f32,
        rgb: Warna,
        s: &str,
        jenis: Name,
        batas: Option<f32>,
    ) {
        let font = if jenis == SERIF {
            &mut self.serif
        } else {
            &mut self.sans
        };
        let mut lebar = 0.;
        let mut teks = Vec::new();
        for ch in s.chars() {
            let g = font.font.glyph_index(ch).unwrap_or(GlyphId(0));
            font.glyph.insert(g.0, ch);
            teks.extend_from_slice(&g.0.to_be_bytes());
            lebar += f32::from(font.font.glyph_hor_advance(g).unwrap_or(0));
        }
        let ukuran = batas.map_or(size, |w| {
            size.min(w * f32::from(font.font.units_per_em()) / lebar.max(1.))
        });
        self.tinta(rgb);
        self.c
            .begin_text()
            .set_font(jenis, ukuran)
            .next_line(x, TINGGI - y)
            .show(Str(&teks))
            .end_text();
    }

    // Motif bintang delapan di pita judul. Potong di batas cetak.
    fn ornamen(&mut self) {
        let rotasi = std::f32::consts::FRAC_1_SQRT_2;
        self.c
            .save_state()
            .rect(690., TINGGI - 120., 124., 48.)
            .clip_nonzero()
            .end_path()
            .set_stroke_rgb(0.65, 0.56, 0.39)
            .set_line_width(0.65);
        for (cx, cy, radius) in [
            (769., 96., 43.),
            (709., 96., 16.),
            (806., 59., 17.),
            (806., 133., 17.),
        ] {
            self.c
                .save_state()
                .transform([1., 0., 0., 1., cx, TINGGI - cy]);
            for _ in 0..8 {
                self.c
                    .move_to(0., radius)
                    .line_to(radius * 0.41, radius * 0.41)
                    .line_to(0., radius * 0.29)
                    .line_to(-radius * 0.41, radius * 0.41)
                    .close_path()
                    .stroke()
                    .transform([rotasi, rotasi, -rotasi, rotasi, 0., 0.]);
            }
            self.c.restore_state();
        }
        self.c.restore_state();
    }
    fn kop(&mut self, k: &Kalender, judul: &str, no: usize) {
        self.c
            .save_state()
            .transform([42., 0., 0., 42., 24., TINGGI - 65.])
            .x_object(Name(b"ICN"))
            .restore_state();
        self.teks(72., 37., 11., TINTA, "MA INSAN CENDEKIA NUSANTARA");
        self.teks(72., 52., 8.5, ABU, "PURWAKARTA    /    BIDANG KURIKULUM");
        self.tinta(TINTA);
        pena(&mut self.c);
        self.judul(728., 48., 23., TINTA, "irsyads");
        self.teks(730., 58., 7., ABU, "C U R R I C U L U M");
        self.kotak(TEPI, 72., 786., 48., TINTA);
        self.kotak(TEPI, 72., 5., 48., EMAS);
        self.ornamen();
        self.judul(46., 104., 25., PUTIH, judul);
        self.muat(
            474.,
            91.,
            210.,
            9.,
            EMAS,
            &format!("TAHUN PELAJARAN  {}     /     VERSI  {}", k.tahun, k.versi),
        );
        self.teks(474., 106., 10., PUTIH, k.status.label());
        self.kotak(TEPI, 551., 786., 0.7, GARIS);
        self.muat(TEPI, 567., 458., 8., ABU, &k.sumber);
        self.teks(
            533.,
            567.,
            8.,
            ABU,
            "curriculum.irsyads.com/kurikulum/kalender/",
        );
        self.kotak(774., 555., 1.2, 15., EMAS);
        self.teks(794., 567., 9., TINTA, &format!("{no:02}"));
    }

    fn ringkasan(&mut self, k: &Kalender, daftar: &[Date], no: usize) {
        self.kop(k, "Kalender akademik", no);
        self.kotak(28., 133., 150., 129., PASIR);
        self.judul(38., 153., 13., TINTA, "Panduan warna");
        for (i, j) in Jenis::SEMUA.into_iter().enumerate() {
            let y = 169. + nilai(i) * 15.;
            self.kotak(39., y - 6., 7., 7., warna(j));
            self.teks(53., y, 8.8, TINTA, j.label());
        }
        self.teks(38., 237., 7.7, ABU, "Garis warna di bawah tanggal");
        self.teks(38., 248., 7.7, ABU, "menunjukkan jenis agenda.");
        for (i, &b) in daftar.iter().enumerate() {
            let x = TEPI + nilai((i + 1) % 5) * 159.;
            let y = 133. + nilai((i + 1) / 5) * 139.;
            self.mini(k, b, x, y);
        }
    }

    fn mini(&mut self, sumber: &Kalender, bln: Date, x: f32, y: f32) {
        let acara = sumber
            .kegiatan
            .iter()
            .filter(|e| dalam(e, bln))
            .collect::<Vec<_>>();
        self.judul(x + 4., y + 14., 13.5, TINTA, &bulan(bln));
        self.kotak(x, y + 20., 150., 15., [238, 243, 246]);
        for (i, n) in HARI.iter().enumerate() {
            self.teks(
                x + 5. + nilai(i) * 21.,
                y + 30.,
                7.,
                if i == 6 { warna(Jenis::Libur) } else { ABU },
                &n[..3],
            );
        }
        for (i, d) in pekan(bln).enumerate() {
            if let Some(d) = d {
                let cx = x + 11. + nilai(i % 7) * 21.;
                let cy = y + 47. + nilai(i / 7) * 15.;
                let iso = d.to_string();
                self.teks(
                    cx - if d.day() > 9 { 5. } else { 2.5 },
                    cy,
                    8.6,
                    if i % 7 == 6 {
                        warna(Jenis::Libur)
                    } else {
                        TINTA
                    },
                    &d.day().to_string(),
                );
                let kategori = Jenis::SEMUA
                    .into_iter()
                    .filter(|j| acara.iter().any(|e| e.jenis == *j && pada(e, &iso)))
                    .collect::<Vec<_>>();
                for (p, j) in kategori.iter().enumerate() {
                    let panjang = 15. / nilai(kategori.len());
                    self.kotak(
                        cx - 7.5 + nilai(p) * panjang,
                        cy + 1.7,
                        panjang - 0.6,
                        2.25,
                        warna(*j),
                    );
                }
            }
        }
        self.kotak(x, y + 129., 150., 0.5, GARIS);
    }

    fn bulanan(&mut self, sumber: &Kalender, bln: Date, acara: &[&Kegiatan], no: usize) {
        self.kop(sumber, &bulan(bln), no);
        let mut x = TEPI;
        for j in Jenis::SEMUA {
            self.kotak(x, 137., 8., 8., warna(j));
            self.teks(x + 14., 145., 9.3, TINTA, j.label());
            x += if j == Jenis::Belajar { 116. } else { 96. };
        }
        self.teks(548., 145., 9., ABU, "AGENDA BULAN INI");
        self.teks(713., 145., 9., ABU, "KETERANGAN");
        let tinggi = 359. / nilai(pekan(bln).count() / 7);
        self.kotak(TEPI, 160., 505., 381., GARIS);
        for (i, n) in HARI.iter().enumerate() {
            let x = TEPI + 72. * nilai(i);
            self.kotak(
                x + 0.7,
                160.7,
                71.3,
                21.,
                if i == 6 {
                    pucat(Jenis::Libur)
                } else {
                    [237, 242, 247]
                },
            );
            self.teks(
                x + 7.,
                175.,
                9.2,
                if i == 6 { warna(Jenis::Libur) } else { ABU },
                n,
            );
        }
        for (i, d) in pekan(bln).enumerate() {
            let x = TEPI + 72. * nilai(i % 7);
            let y = 181.5 + tinggi * nilai(i / 7);
            let minggu = i % 7 == 6;
            let latar = if d.is_none() {
                [247, 248, 249]
            } else if minggu {
                [255, 249, 247]
            } else {
                PUTIH
            };
            self.kotak(x + 0.7, y + 0.7, 71.3, tinggi - 0.7, latar);
            if let Some(d) = d {
                self.teks(
                    x + 6.,
                    y + 17.,
                    12.5,
                    if minggu { warna(Jenis::Libur) } else { TINTA },
                    &d.day().to_string(),
                );
                let iso = d.to_string();
                let list = acara.iter().filter(|e| pada(e, &iso)).collect::<Vec<_>>();
                for (p, e) in list.iter().take(2).enumerate() {
                    let atas = y + 23. + nilai(p) * 16.;
                    self.kotak(x + 4., atas, 64., 14., pucat(e.jenis));
                    self.kotak(x + 4., atas, 1.5, 14., warna(e.jenis));
                    self.muat(x + 7., atas + 9.6, 59., 7.9, warna(e.jenis), &e.judul);
                }
                if list.len() > 2 {
                    self.teks(x + 48., y + 16., 8., ABU, &format!("+{}", list.len() - 2));
                }
            }
        }
        for (i, e) in acara.iter().enumerate() {
            let y = 160. + nilai(i) * 21.;
            self.kotak(547., y, 266., 0.65, GARIS);
            self.kotak(548., y + 5., 3., 11., warna(e.jenis));
            self.teks(556., y + 14., 8.8, warna(e.jenis), &singkat(e, bln));
            self.muat(595., y + 14., 113., 9.2, TINTA, &e.judul);
            self.muat(713., y + 14., 100., 8.3, ABU, e.kepastian.label());
        }
        self.kotak(547., 504., 267., 37., PASIR);
        self.teks(
            557.,
            519.,
            8.5,
            TINTA,
            "Catatan dan rincian waktu tersedia di situs.",
        );
        self.teks(
            557.,
            532.,
            8.5,
            ABU,
            "Periksa pembaruan jadwal sebelum bepergian.",
        );
    }
}
fn nilai(i: usize) -> f32 {
    f32::from(u16::try_from(i).expect("Indeks pada satu halaman"))
}

pub(super) fn buat(k: &Kalender, mode: Pilihan) -> Vec<u8> {
    let mut pdf = Pdf::new();
    let mut id = Ref::new(1);
    let akar = id.bump();
    let halaman = id.bump();
    let logo = id.bump();
    pdf.catalog(akar).pages(halaman);
    pdf.document_info(id.bump())
        .title(TextStr("Kalender akademik MA Insan Cendekia Nusantara"));
    lambang(&mut pdf, logo);
    let mut r = Kertas {
        c: Content::new(),
        sans: Huruf::baru(
            id.bump(),
            include_bytes!("../../assets/fonts/jakarta-semibold.ttf"),
        ),
        serif: Huruf::baru(id.bump(), include_bytes!("../../assets/fonts/playfair.ttf")),
    };
    let mut lembar = vec![];
    let mut simpan = |r: &mut Kertas, no: &mut Ref| {
        let pid = no.bump();
        let isi = no.bump();
        let tautan = no.bump();
        lembar.push(pid);
        let mut p = pdf.page(pid);
        p.parent(halaman)
            .media_box(Rect::new(0., 0., LEBAR, TINGGI))
            .contents(isi)
            .annotations([tautan]);
        let mut res = p.resources();
        res.fonts().pair(SANS, r.sans.id).pair(SERIF, r.serif.id);
        res.x_objects().pair(Name(b"ICN"), logo);
        res.finish();
        p.finish();
        let mut link = pdf.annotation(tautan);
        link.subtype(AnnotationType::Link)
            .rect(Rect::new(531., 22., 735., 39.))
            .contents(TextStr("Lihat kalender terbaru"));
        link.border_style().width(0.);
        link.action()
            .action_type(ActionType::Uri)
            .uri(Str(b"https://curriculum.irsyads.com/kurikulum/kalender/"));
        link.finish();
        pdf.stream(isi, &std::mem::replace(&mut r.c, Content::new()).finish());
    };
    let daftar = match mode {
        Pilihan::Bulan(b) => vec![b],
        _ => rentang_bulan(k),
    };
    let mut n = 1;
    if !matches!(mode, Pilihan::Bulan(_)) {
        for batch in daftar.chunks(14) {
            r.ringkasan(k, batch, n);
            simpan(&mut r, &mut id);
            n += 1;
        }
    }
    if !matches!(mode, Pilihan::Poster) {
        for b in daftar {
            let acara = k
                .kegiatan
                .iter()
                .filter(|e| dalam(e, b))
                .collect::<Vec<_>>();
            for i in 0..acara.len().div_ceil(16).max(1) {
                let bagian = &acara[i * 16..((i + 1) * 16).min(acara.len())];
                r.bulanan(k, b, bagian, n);
                simpan(&mut r, &mut id);
                n += 1;
            }
        }
    }
    r.sans
        .simpan(&mut pdf, Name(b"PlusJakartaSans-SemiBold"), &mut id);
    r.serif
        .simpan(&mut pdf, Name(b"PlayfairDisplay-SemiBold"), &mut id);
    pdf.pages(halaman)
        .kids(lembar.iter().copied())
        .count(i32::try_from(lembar.len()).unwrap());
    pdf.finish()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::Isi;

    #[test]
    fn pdf_dari_kalender_aktif() {
        let k = Kalender::baca(include_str!("../../content/kalender.json")).unwrap();
        if let Some(&b) = rentang_bulan(&k).first() {
            for mode in [Pilihan::Poster, Pilihan::Bulan(b), Pilihan::Lengkap] {
                let hasil = buat(&k, mode);
                assert!(hasil.starts_with(b"%PDF-1.7"));
                assert!(hasil.ends_with(b"%%EOF\n") || hasil.ends_with(b"%%EOF"));
            }
        }
    }
}
