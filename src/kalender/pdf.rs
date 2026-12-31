//! PDF A3 dan A4 vektor. Satu salinan font dan lambang untuk semua halaman.
//! Hanya data publik dari kalender yang sedang dibaca pengunjung.
mod bulanan;
mod delima;
mod seni;
mod tahunan;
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
    Seri,
    Bulan(Date),
    Poster,
    Klasik,
    Tahunan,
}

type Warna = [u8; 3];
const TINTA: Warna = [13, 34, 60];
const ABU: Warna = [71, 91, 111];
const GARIS: Warna = [217, 224, 229];
const EMAS: Warna = [244, 197, 115];
const PUTIH: Warna = [255, 255, 255];
const LEBAR: f32 = 841.89;
const TINGGI: f32 = 595.28;
const SITUS: &str = "https://curriculum.irsyads.com/kurikulum/kalender/";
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

struct Kertas {
    c: Content,
    sans: Huruf,
    serif: Huruf,
    amiri: Huruf,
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
    fn tengah(&mut self, x: f32, y: f32, size: f32, rgb: Warna, s: &str) {
        let huruf = &self.sans.font;
        let lebar: f32 = s
            .chars()
            .filter_map(|ch| huruf.glyph_index(ch))
            .filter_map(|id| huruf.glyph_hor_advance(id))
            .map(f32::from)
            .sum();
        self.teks(
            x - 0.5 * size * lebar / f32::from(huruf.units_per_em()),
            y,
            size,
            rgb,
            s,
        );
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

    fn kaki(&mut self, k: &Kalender, no: usize, lebar: f32, tinggi: f32, tepi: f32) {
        let x = lebar - tepi;
        let y = tinggi - 18.;
        self.muat(tepi, y, x - tepi - 339., 8., ABU, &k.sumber);
        self.teks(x - 318., y, 8., ABU, "Mitra digital  ·  irsyads.com");
        self.teks(
            x - 195.,
            y,
            8.,
            TINTA,
            "curriculum.irsyads.com/kurikulum/kalender/",
        );
        self.teks(x - 12., y, 8., TINTA, &format!("{no:02}"));
    }
}
fn nilai(i: usize) -> f32 {
    f32::from(u16::try_from(i).expect("Indeks pada satu halaman"))
}

pub(super) fn jumlah_halaman(k: &Kalender) -> (usize, usize) {
    let n = tahunan::petak(k, &rentang_bulan(k)).len();
    (
        n.div_ceil(tahunan::A3.kapasitas()),
        n.div_ceil(tahunan::A4.kapasitas()),
    )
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
        amiri: Huruf::baru(id.bump(), include_bytes!("../../assets/fonts/amiri.ttf")),
        serif: Huruf::baru(id.bump(), include_bytes!("../../assets/fonts/playfair.ttf")),
    };
    let mut lembar = vec![];
    let mut simpan = |r: &mut Kertas, no: &mut Ref, lebar: f32, tinggi: f32| {
        let pid = no.bump();
        let isi = no.bump();
        let tautan = no.bump();
        lembar.push(pid);
        let mut p = pdf.page(pid);
        p.parent(halaman)
            .media_box(Rect::new(0., 0., lebar, tinggi))
            .contents(isi)
            .annotations([tautan]);
        let mut res = p.resources();
        let mut font = res.fonts();
        font.pair(SANS, r.sans.id).pair(SERIF, r.serif.id);
        font.pair(Name(b"Amiri"), r.amiri.id);
        font.finish();
        res.x_objects().pair(Name(b"ICN"), logo);
        res.finish();
        p.finish();
        let mut link = pdf.annotation(tautan);
        link.subtype(AnnotationType::Link)
            .rect(if matches!(mode, Pilihan::Poster) {
                Rect::new(lebar - 224., 15., lebar - 38., 32.)
            } else {
                Rect::new(lebar - 226., 12., lebar - 45., 28.)
            })
            .contents(TextStr("Lihat kalender terbaru"));
        link.border_style().width(0.);
        link.action()
            .action_type(ActionType::Uri)
            .uri(Str(SITUS.as_bytes()));
        link.finish();
        pdf.stream(isi, &std::mem::replace(&mut r.c, Content::new()).finish());
    };
    let daftar = match mode {
        Pilihan::Bulan(b) => vec![b],
        _ => rentang_bulan(k),
    };
    let mut n = 1;
    if matches!(mode, Pilihan::Poster) {
        for batch in tahunan::petak(k, &daftar).chunks(tahunan::A3.kapasitas()) {
            r.delima(k, batch, n);
            simpan(&mut r, &mut id, LEBAR, 2. * TINGGI);
            n += 1;
        }
    } else if !matches!(mode, Pilihan::Bulan(_) | Pilihan::Seri) {
        let kisi = if matches!(mode, Pilihan::Klasik) {
            tahunan::A3
        } else {
            tahunan::A4
        };
        for batch in tahunan::petak(k, &daftar).chunks(kisi.kapasitas()) {
            r.tahunan(k, kisi, batch, n);
            simpan(&mut r, &mut id, kisi.lebar, kisi.tinggi);
            n += 1;
        }
    }
    if matches!(mode, Pilihan::Bulan(_) | Pilihan::Lengkap | Pilihan::Seri) {
        for b in daftar {
            let acara = k
                .kegiatan
                .iter()
                .filter(|e| dalam(e, b))
                .collect::<Vec<_>>();
            for i in 0..acara.len().div_ceil(16).max(1) {
                let bagian = &acara[i * 16..((i + 1) * 16).min(acara.len())];
                r.dinding(k, b, bagian, n);
                simpan(&mut r, &mut id, TINGGI, LEBAR);
                n += 1;
            }
        }
    }
    r.sans
        .simpan(&mut pdf, Name(b"PlusJakartaSans-SemiBold"), &mut id);
    r.amiri.simpan(&mut pdf, Name(b"Amiri-Regular"), &mut id);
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
            for mode in [
                Pilihan::Poster,
                Pilihan::Klasik,
                Pilihan::Tahunan,
                Pilihan::Bulan(b),
                Pilihan::Lengkap,
                Pilihan::Seri,
            ] {
                let hasil = buat(&k, mode);
                assert!(hasil.starts_with(b"%PDF-1.7"));
                assert!(hasil.ends_with(b"%%EOF\n") || hasil.ends_with(b"%%EOF"));
            }
        }
    }
}
