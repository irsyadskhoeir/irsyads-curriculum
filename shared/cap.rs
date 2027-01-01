//! Pembubuhan goresan tanda tangan vektor dan lembar pengesahan A4 dengan `lopdf`.
//! Murni: menerima `&[u8]` PDF asal + data pengesahan, mengembalikan `Vec<u8>` PDF akhir.
use lopdf::content::{Content, Operation};
use lopdf::{
    Dictionary, Document, LoadOptions, Object, ObjectId, Stream, StringFormat, dictionary,
};
use qrcodegen::{QrCode, QrCodeEcc};

pub const MAX_PDF_BYTES: usize = 5 * 1024 * 1024;
pub const MAX_PDF_HALAMAN: u32 = 60;
/// Memori Worker 128 MB. Berkas kecil dapat mengembang sangat besar saat dibongkar.
const MAX_BONGKAR: usize = 24 * 1024 * 1024;
const AKTIF: &str =
    "PDF memuat skrip, formulir dinamis, atau tindakan otomatis. Cetak ulang sebagai PDF biasa.";
const LAMPIRAN: &str =
    "PDF memuat berkas lampiran atau media. Cetak ulang sebagai PDF biasa tanpa lampiran.";
const BERTANDA: &str =
    "PDF ini sudah bertanda tangan digital. Unggah versi tanpa tanda tangan digital.";

const A4_W: f64 = 595.28;
const A4_H: f64 = 841.89;
const PERINGATAN_1: &str =
    "Tanda tangan elektronik internal madrasah, bukan tanda tangan tersertifikasi.";
const PERINGATAN_2: &str =
    "Dokumen yang mensyaratkan sertifikat elektronik tetap memakai penyelenggara resmi.";

#[derive(Clone, Debug)]
pub struct CapLetak {
    pub halaman: u32,
    pub x: f64,
    pub y: f64,
    pub lebar: f64,
}

#[derive(Clone, Debug)]
pub struct CapGoresan {
    pub garis: Vec<Vec<[u16; 2]>>,
    pub teks: String,
}

#[derive(Clone, Debug)]
pub struct CapPenanda {
    pub urutan: usize,
    pub nama: String,
    pub jabatan: String,
    pub waktu: i64,
    pub letak: CapLetak,
    pub goresan: CapGoresan,
}

#[derive(Clone, Debug)]
pub struct CapData {
    pub kode: String,
    pub judul: String,
    pub jenis: String,
    pub rujukan: String,
    pub sha256_asal: String,
    pub kode_cek: String,
    pub alamat_cek: String,
    pub penanda: Vec<CapPenanda>,
}

fn nama_sama(doc: &Document, d: &Dictionary, kunci: &[u8], isi: &[&[u8]]) -> bool {
    d.get(kunci)
        .and_then(|o| doc.dereference(o))
        .and_then(|(_, o)| o.as_name().map(|n| isi.contains(&n)))
        .unwrap_or(false)
}

/// Menolak isi yang dapat berjalan sendiri atau membawa berkas lain.
/// Tautan biasa, daftar isi, dan gambar pindaian tetap diterima.
fn periksa_isi(doc: &Document, o: &Object, dalam: usize) -> Result<(), &'static str> {
    if dalam > 64 {
        return Err("Struktur PDF terlalu dalam.");
    }
    let d = match o {
        Object::Array(a) => return a.iter().try_for_each(|x| periksa_isi(doc, x, dalam + 1)),
        Object::Dictionary(d) => d,
        Object::Stream(s) => &s.dict,
        _ => return Ok(()),
    };
    if d.has(b"ByteRange") || (nama_sama(doc, d, b"FT", &[b"Sig"]) && d.has(b"V")) {
        return Err(BERTANDA);
    }
    let aksi: &[&[u8]] = &[
        b"JavaScript",
        b"Launch",
        b"SubmitForm",
        b"ImportData",
        b"Rendition",
        b"GoToE",
        b"RichMediaExecute",
    ];
    // Nama huruf di `Resources` bebas, jadi `AA` hanya dihitung pada halaman, katalog, dan anotasi.
    let pemilik = [&b"Type"[..], b"Subtype", b"FT", b"Pages", b"Contents"]
        .iter()
        .any(|k| d.has(k));
    if nama_sama(doc, d, b"S", aksi)
        || d.has(b"JavaScript")
        || d.has(b"XFA")
        || (d.has(b"AA") && pemilik)
    {
        return Err(AKTIF);
    }
    if let Ok((_, buka)) = d.get(b"OpenAction").and_then(|x| doc.dereference(x))
        && buka
            .as_dict()
            .is_ok_and(|a| !nama_sama(doc, a, b"S", &[b"GoTo"]))
    {
        return Err(AKTIF);
    }
    if d.has(b"EmbeddedFiles")
        || (d.has(b"EF") && (d.has(b"F") || d.has(b"UF")))
        || nama_sama(doc, d, b"Type", &[b"EmbeddedFile"])
        || nama_sama(
            doc,
            d,
            b"Subtype",
            &[
                b"FileAttachment",
                b"RichMedia",
                b"Movie",
                b"Sound",
                b"Screen",
                b"3D",
            ],
        )
    {
        return Err(LAMPIRAN);
    }
    d.iter()
        .try_for_each(|(_, x)| periksa_isi(doc, x, dalam + 1))
}

/// Membuka dan memeriksa PDF mentah tanpa panik. Mengembalikan dokumen dan jumlah halamannya.
fn muat_pdf(bytes: &[u8]) -> Result<(Document, u32), &'static str> {
    if bytes.is_empty() {
        return Err("Berkas PDF kosong.");
    }
    if bytes.len() > MAX_PDF_BYTES {
        return Err("Ukuran berkas PDF melebihi batas 5 MB.");
    }
    if !bytes.starts_with(b"%PDF-") {
        return Err("Berkas harus berupa PDF yang diawali %PDF-.");
    }
    // Menulis ulang berkas akan merusak tanda tangan digital yang sudah ada.
    if bytes.windows(10).any(|w| w == b"/ByteRange") {
        return Err(BERTANDA);
    }
    let opsi = LoadOptions::with_max_decompressed_size(MAX_BONGKAR);
    let doc = Document::load_mem_with_options(bytes, opsi)
        .map_err(|_| "Berkas PDF rusak atau tidak dapat dibaca.")?;
    // `was_encrypted`: berkas bersandi kosong dibuka otomatis oleh pustaka.
    if doc.is_encrypted() || doc.was_encrypted() || doc.trailer.has(b"Encrypt") {
        return Err("PDF terenkripsi tidak didukung.");
    }
    // Berkas terpotong dapat dipulihkan pustaka, tetapi isinya bisa berkurang.
    if doc.xref_recovery.is_some() {
        return Err("Berkas PDF rusak atau tidak lengkap. Simpan ulang sebagai PDF.");
    }
    let pages = doc.get_pages();
    if pages.is_empty() {
        return Err("PDF tidak memiliki halaman.");
    }
    let jumlah = u32::try_from(pages.len()).map_err(|_| "Jumlah halaman tidak valid.")?;
    if jumlah > MAX_PDF_HALAMAN {
        return Err("Jumlah halaman PDF melebihi batas 60 halaman.");
    }
    doc.objects
        .values()
        .try_for_each(|o| periksa_isi(&doc, o, 0))?;
    Ok((doc, jumlah))
}

/// Memeriksa keabsahan PDF dan mengembalikan jumlah halamannya.
pub fn periksa_pdf(bytes: &[u8]) -> Result<u32, &'static str> {
    muat_pdf(bytes).map(|(_, jumlah)| jumlah)
}

/// Mengonversi teks UTF-8 ke byte `WinAnsiEncoding`; karakter di luar WinAnsi diganti aman.
pub fn ke_winansi(teks: &str) -> Vec<u8> {
    let mut out = Vec::with_capacity(teks.len());
    for ch in teks.chars() {
        let b = match ch {
            '\u{0020}'..='\u{007E}' => ch as u8,
            '\t' | '\n' | '\r' | '\u{00A0}' => b' ',
            '\u{00A1}'..='\u{00FF}' => ch as u8,
            '\u{2013}' => 0x96,
            '\u{2014}' => 0x97,
            '\u{2018}' => 0x91,
            '\u{2019}' => 0x92,
            '\u{201C}' => 0x93,
            '\u{201D}' => 0x94,
            '\u{2022}' => 0x95,
            '\u{2026}' => 0x85,
            _ => b'?',
        };
        out.push(b);
    }
    out
}

fn format_wib(epoch: i64) -> String {
    let wib = epoch.saturating_add(7 * 3600);
    match time::OffsetDateTime::from_unix_timestamp(wib) {
        Ok(dt) => format!(
            "{:04}-{:02}-{:02} {:02}:{:02} WIB",
            dt.year(),
            u8::from(dt.month()),
            dt.day(),
            dt.hour(),
            dt.minute()
        ),
        Err(_) => "-".into(),
    }
}

fn obj_f64(doc: &Document, obj: &Object) -> Option<f64> {
    let (_, resolved) = doc.dereference(obj).ok()?;
    match resolved {
        Object::Real(v) if v.is_finite() => Some(*v),
        Object::Integer(v) => Some(*v as f64),
        _ => None,
    }
}

fn cari_warisan<'a>(doc: &'a Document, mut id: ObjectId, key: &[u8]) -> Option<&'a Object> {
    for _ in 0..32 {
        let dict = doc.get_object(id).ok()?.as_dict().ok()?;
        if let Ok(val) = dict.get(key) {
            return doc.dereference(val).ok().map(|(_, o)| o);
        }
        match dict.get(b"Parent").ok() {
            Some(Object::Reference(parent)) => id = *parent,
            _ => break,
        }
    }
    None
}

/// Kotak yang tampak di layar: `CropBox` bila ada, selain itu `MediaBox`.
fn kotak_halaman(doc: &Document, page_id: ObjectId) -> [f64; 4] {
    let fallback = [0.0, 0.0, A4_W, A4_H];
    let Some(Object::Array(arr)) =
        cari_warisan(doc, page_id, b"CropBox").or_else(|| cari_warisan(doc, page_id, b"MediaBox"))
    else {
        return fallback;
    };
    if arr.len() < 4 {
        return fallback;
    }
    let (Some(a), Some(b), Some(c), Some(d)) = (
        obj_f64(doc, &arr[0]),
        obj_f64(doc, &arr[1]),
        obj_f64(doc, &arr[2]),
        obj_f64(doc, &arr[3]),
    ) else {
        return fallback;
    };
    let x0 = a.min(c);
    let y0 = b.min(d);
    let x1 = a.max(c);
    let y1 = b.max(d);
    if (x1 - x0) < 10.0 || (y1 - y0) < 10.0 {
        return fallback;
    }
    [x0, y0, x1, y1]
}

fn rotate_halaman(doc: &Document, page_id: ObjectId) -> i32 {
    let Some(Object::Integer(deg)) = cari_warisan(doc, page_id, b"Rotate") else {
        return 0;
    };
    let norm = ((*deg % 360) + 360) % 360;
    match norm {
        90 => 90,
        180 => 180,
        270 => 270,
        _ => 0,
    }
}

fn op_rg(r: f64, g: f64, b: f64) -> Operation {
    Operation::new(
        "rg",
        vec![Object::Real(r), Object::Real(g), Object::Real(b)],
    )
}

fn op_stroke_rg(r: f64, g: f64, b: f64) -> Operation {
    Operation::new(
        "RG",
        vec![Object::Real(r), Object::Real(g), Object::Real(b)],
    )
}

fn op_re(x: f64, y: f64, w: f64, h: f64) -> Operation {
    Operation::new(
        "re",
        vec![
            Object::Real(x),
            Object::Real(y),
            Object::Real(w),
            Object::Real(h),
        ],
    )
}

fn op_move(x: f64, y: f64) -> Operation {
    Operation::new("m", vec![Object::Real(x), Object::Real(y)])
}

fn op_line(x: f64, y: f64) -> Operation {
    Operation::new("l", vec![Object::Real(x), Object::Real(y)])
}

fn op_teks(font: &[u8], ukuran: f64, x: f64, y: f64, teks: &str) -> Vec<Operation> {
    let lit = Object::String(ke_winansi(teks), StringFormat::Literal);
    vec![
        Operation::new("BT", vec![]),
        Operation::new(
            "Tf",
            vec![Object::Name(font.to_vec()), Object::Real(ukuran)],
        ),
        Operation::new("Td", vec![Object::Real(x), Object::Real(y)]),
        Operation::new("Tj", vec![lit]),
        Operation::new("ET", vec![]),
    ]
}

fn bungkus_teks(teks: &str, maks: usize) -> Vec<String> {
    if maks == 0 {
        return Vec::new();
    }
    let mut hasil = Vec::new();
    let mut baris = String::new();
    for kata in teks.split_whitespace() {
        let kata_len = kata.chars().count();
        if baris.is_empty() {
            if kata_len <= maks {
                baris.push_str(kata);
            } else {
                let mut potongan = String::new();
                for ch in kata.chars() {
                    if potongan.chars().count() >= maks {
                        hasil.push(potongan);
                        potongan = String::new();
                    }
                    potongan.push(ch);
                }
                baris = potongan;
            }
        } else if baris.chars().count() + 1 + kata_len <= maks {
            baris.push(' ');
            baris.push_str(kata);
        } else {
            hasil.push(baris);
            baris = String::new();
            if kata_len <= maks {
                baris.push_str(kata);
            } else {
                let mut potongan = String::new();
                for ch in kata.chars() {
                    if potongan.chars().count() >= maks {
                        hasil.push(potongan);
                        potongan = String::new();
                    }
                    potongan.push(ch);
                }
                baris = potongan;
            }
        }
    }
    if !baris.is_empty() {
        hasil.push(baris);
    }
    if hasil.is_empty() {
        hasil.push(String::new());
    }
    hasil
}

/// Menggambar goresan vektor (atau nama teks bila tanpa gambar) di kotak `(bx, by, bw, bh)`
/// dalam ruang koordinat standar PDF (origin kiri-bawah).
fn gambar_goresan(
    ops: &mut Vec<Operation>,
    goresan: &CapGoresan,
    bx: f64,
    by: f64,
    bw: f64,
    bh: f64,
    tebal: f64,
) {
    ops.push(Operation::new("q", vec![]));
    ops.push(op_stroke_rg(0.06, 0.15, 0.30));
    ops.push(op_rg(0.06, 0.15, 0.30));
    if !goresan.garis.is_empty() {
        ops.push(Operation::new("w", vec![Object::Real(tebal)]));
        ops.push(Operation::new("J", vec![Object::Integer(1)]));
        ops.push(Operation::new("j", vec![Object::Integer(1)]));
        let pad_x = bw * 0.04;
        let pad_y = bh * 0.06;
        let iw = (bw - 2.0 * pad_x).max(1.0);
        let ih = (bh - 2.0 * pad_y).max(1.0);
        for garis in &goresan.garis {
            if let Some(&[x0, y0]) = garis.first() {
                let px0 = bx + pad_x + (f64::from(x0) / 1000.0) * iw;
                let py0 = by + pad_y + (1.0 - f64::from(y0) / 1000.0) * ih;
                ops.push(op_move(px0, py0));
                if garis.len() == 1 {
                    ops.push(op_line(px0 + 0.5, py0));
                } else {
                    for &[x, y] in &garis[1..] {
                        let px = bx + pad_x + (f64::from(x) / 1000.0) * iw;
                        let py = by + pad_y + (1.0 - f64::from(y) / 1000.0) * ih;
                        ops.push(op_line(px, py));
                    }
                }
                ops.push(Operation::new("S", vec![]));
            }
        }
    } else if !goresan.teks.trim().is_empty() {
        let teks = goresan.teks.trim();
        let len = teks.chars().count().max(1) as f64;
        let ukuran = (bw / (len * 0.56)).clamp(7.5, (bh * 0.48).min(15.0));
        let tx = bx + 4.0;
        let ty = by + (bh - ukuran) * 0.5 + 2.0;
        ops.extend(op_teks(b"FTTDI", ukuran, tx, ty, teks));
    }
    ops.push(Operation::new("Q", vec![]));
}

fn buat_font(doc: &mut Document, base: &str) -> ObjectId {
    doc.add_object(dictionary! {
        "Type" => "Font",
        "Subtype" => "Type1",
        "BaseFont" => base,
        "Encoding" => "WinAnsiEncoding",
    })
}

fn pastikan_font_halaman(
    doc: &mut Document,
    page_id: ObjectId,
    font_reg: ObjectId,
    font_italic: ObjectId,
) -> Result<(), &'static str> {
    let mut res_dict = match cari_warisan(doc, page_id, b"Resources") {
        Some(Object::Dictionary(d)) => d.clone(),
        _ => Dictionary::new(),
    };
    let mut font_dict = match res_dict.get(b"Font").ok() {
        Some(obj) => match doc.dereference(obj).ok().map(|(_, o)| o) {
            Some(Object::Dictionary(d)) => d.clone(),
            _ => Dictionary::new(),
        },
        None => Dictionary::new(),
    };
    font_dict.set("FTTD", Object::Reference(font_reg));
    font_dict.set("FTTDI", Object::Reference(font_italic));
    let font_dict_id = doc.add_object(Object::Dictionary(font_dict));
    res_dict.set("Font", Object::Reference(font_dict_id));
    let res_id = doc.add_object(Object::Dictionary(res_dict));
    let page_dict = doc
        .get_object_mut(page_id)
        .and_then(Object::as_dict_mut)
        .map_err(|_| "Halaman PDF tidak dapat diperbarui.")?;
    page_dict.set("Resources", Object::Reference(res_id));
    Ok(())
}

fn pasang_cap_halaman(
    doc: &mut Document,
    page_id: ObjectId,
    penanda: &[&CapPenanda],
    font_reg: ObjectId,
    font_italic: ObjectId,
) -> Result<(), &'static str> {
    let [x0, y0, x1, y1] = kotak_halaman(doc, page_id);
    let raw_w = x1 - x0;
    let raw_h = y1 - y0;
    let rotate = rotate_halaman(doc, page_id);
    let (vis_w, vis_h, ctm): (f64, f64, [f64; 6]) = match rotate {
        90 => (raw_h, raw_w, [0.0, 1.0, -1.0, 0.0, x1, y0]),
        180 => (raw_w, raw_h, [-1.0, 0.0, 0.0, -1.0, x1, y1]),
        270 => (raw_h, raw_w, [0.0, -1.0, 1.0, 0.0, x0, y1]),
        _ => (raw_w, raw_h, [1.0, 0.0, 0.0, 1.0, x0, y0]),
    };

    let mut ops: Vec<Operation> = Vec::new();
    let ada_konten_lama = doc
        .get_object(page_id)
        .and_then(Object::as_dict)
        .is_ok_and(|d| d.get(b"Contents").is_ok());
    if ada_konten_lama {
        ops.push(Operation::new("Q", vec![]));
    }
    ops.push(Operation::new("q", vec![]));
    ops.push(Operation::new(
        "cm",
        ctm.into_iter().map(Object::Real).collect(),
    ));

    for p in penanda {
        let bw = (p.letak.lebar * vis_w).clamp(36.0, vis_w);
        let bh = (bw * 0.42).clamp(24.0, vis_h * 0.35);
        let lx = (p.letak.x * vis_w).clamp(0.0, (vis_w - bw).max(0.0));
        let top_y = p.letak.y * vis_h;
        let ly = (vis_h - top_y - bh).clamp(0.0, (vis_h - bh).max(0.0));
        let label_h = 11.0_f64;
        let sig_h = (bh - label_h).max(16.0);
        gambar_goresan(&mut ops, &p.goresan, lx, ly + label_h, bw, sig_h, 1.35);
        ops.push(op_rg(0.20, 0.25, 0.32));
        let caption = format!("{} - {}", p.nama, p.jabatan);
        let potong: String = caption.chars().take(42).collect();
        ops.extend(op_teks(b"FTTD", 6.5, lx + 2.0, ly + 2.0, &potong));
    }
    ops.push(Operation::new("Q", vec![]));

    let bytes = Content { operations: ops }
        .encode()
        .map_err(|_| "Gagal menyusun aliran grafis tanda tangan.")?;
    let stamp_id = doc.add_object(Stream::new(dictionary! {}, bytes));
    pastikan_font_halaman(doc, page_id, font_reg, font_italic)?;

    let existing = doc
        .get_object(page_id)
        .and_then(Object::as_dict)
        .ok()
        .and_then(|d| d.get(b"Contents").ok())
        // Rujukan ke larik harus dibuka; larik di dalam larik tidak sah.
        .map(|o| match doc.dereference(o) {
            Ok((_, a @ Object::Array(_))) => a.clone(),
            _ => o.clone(),
        });
    let new_contents = match existing {
        Some(Object::Reference(orig_id)) => {
            let q_id = doc.add_object(Stream::new(dictionary! {}, b"q\n".to_vec()));
            Object::Array(vec![
                Object::Reference(q_id),
                Object::Reference(orig_id),
                Object::Reference(stamp_id),
            ])
        }
        Some(Object::Array(mut arr)) => {
            let q_id = doc.add_object(Stream::new(dictionary! {}, b"q\n".to_vec()));
            let mut merged = Vec::with_capacity(arr.len() + 2);
            merged.push(Object::Reference(q_id));
            merged.append(&mut arr);
            merged.push(Object::Reference(stamp_id));
            Object::Array(merged)
        }
        _ => Object::Reference(stamp_id),
    };
    let page_dict = doc
        .get_object_mut(page_id)
        .and_then(Object::as_dict_mut)
        .map_err(|_| "Halaman PDF tidak dapat diperbarui.")?;
    page_dict.set("Contents", new_contents);
    Ok(())
}

fn garis_datar(ops: &mut Vec<Operation>, x1: f64, x2: f64, y: f64, tebal: f64) {
    ops.push(Operation::new("w", vec![Object::Real(tebal)]));
    ops.push(op_stroke_rg(0.78, 0.81, 0.85));
    ops.push(op_move(x1, y));
    ops.push(op_line(x2, y));
    ops.push(Operation::new("S", vec![]));
}

fn gambar_qr(ops: &mut Vec<Operation>, isi: &str, x: f64, y: f64, ukuran: f64) {
    let Ok(qr) = QrCode::encode_text(isi, QrCodeEcc::Medium) else {
        return;
    };
    let n = qr.size();
    if n <= 0 {
        return;
    }
    let quiet = 2_i32;
    let total = f64::from(n + quiet * 2);
    let modul = ukuran / total;
    ops.push(Operation::new("q", vec![]));
    ops.push(op_rg(1.0, 1.0, 1.0));
    ops.push(op_re(x, y, ukuran, ukuran));
    ops.push(Operation::new("f", vec![]));
    ops.push(op_stroke_rg(0.78, 0.81, 0.85));
    ops.push(Operation::new("w", vec![Object::Real(0.6)]));
    ops.push(op_re(x, y, ukuran, ukuran));
    ops.push(Operation::new("S", vec![]));
    ops.push(op_rg(0.05, 0.11, 0.21));
    for row in 0..n {
        for col in 0..n {
            if qr.get_module(col, row) {
                let mx = x + f64::from(col + quiet) * modul;
                let my = y + ukuran - f64::from(row + quiet + 1) * modul;
                ops.push(op_re(mx, my, modul, modul));
            }
        }
    }
    ops.push(Operation::new("f", vec![]));
    ops.push(Operation::new("Q", vec![]));
}

fn susun_lembar_pengesahan(data: &CapData) -> Result<Vec<u8>, &'static str> {
    let left = 44.0_f64;
    let right = A4_W - 44.0;
    let width = right - left;
    let mut ops = vec![
        // Pita atas navy madrasah
        op_rg(0.043, 0.114, 0.208),
        op_re(left, A4_H - 96.0, width, 54.0),
        Operation::new("f", vec![]),
        op_rg(0.953, 0.929, 0.886),
    ];
    let header = "LEMBAR PENGESAHAN TANDA TANGAN ELEKTRONIK";
    let sub = "MA ICN · Kurikulum · Pengesahan Internal Madrasah";
    ops.extend(op_teks(b"FTTDB", 13.0, left + 16.0, A4_H - 64.0, header));
    ops.extend(op_teks(b"FTTD", 8.5, left + 16.0, A4_H - 80.0, sub));

    // Kotak pernyataan wajib
    let warn_top = A4_H - 108.0;
    ops.push(op_rg(0.96, 0.94, 0.90));
    ops.push(op_re(left, warn_top - 34.0, width, 34.0));
    ops.push(Operation::new("f", vec![]));
    ops.push(op_rg(0.05, 0.11, 0.21));
    ops.extend(op_teks(
        b"FTTDB",
        8.2,
        left + 10.0,
        warn_top - 14.0,
        PERINGATAN_1,
    ));
    ops.extend(op_teks(
        b"FTTD",
        8.0,
        left + 10.0,
        warn_top - 26.0,
        PERINGATAN_2,
    ));

    // Informasi dokumen
    let mut y = warn_top - 52.0;
    ops.extend(op_teks(b"FTTDB", 9.0, left, y, "Judul dokumen"));
    let judul_baris = bungkus_teks(&data.judul, 68);
    for (i, baris) in judul_baris.iter().take(3).enumerate() {
        let dy = y - (i as f64) * 12.0;
        ops.extend(op_teks(b"FTTD", 9.5, left + 105.0, dy, baris));
    }
    y -= (judul_baris.len().clamp(1, 3) as f64) * 12.0 + 6.0;

    let info_kode = if data.rujukan.is_empty() {
        format!("{} ({})", data.kode, data.jenis.to_uppercase())
    } else {
        format!(
            "{} ({}) · Rujukan {}",
            data.kode,
            data.jenis.to_uppercase(),
            data.rujukan
        )
    };
    ops.extend(op_teks(b"FTTDB", 9.0, left, y, "Kode dokumen"));
    ops.extend(op_teks(b"FTTD", 9.5, left + 105.0, y, &info_kode));
    y -= 16.0;

    ops.extend(op_teks(b"FTTDB", 9.0, left, y, "SHA-256 asal"));
    ops.extend(op_teks(b"FTTD", 8.0, left + 105.0, y, &data.sha256_asal));
    y -= 14.0;
    garis_datar(&mut ops, left, right, y, 0.8);
    y -= 18.0;

    // Header tabel penanda
    ops.push(op_rg(0.90, 0.93, 0.96));
    ops.push(op_re(left, y - 6.0, width, 20.0));
    ops.push(Operation::new("f", vec![]));

    ops.push(op_rg(0.05, 0.11, 0.21));
    let col_no = left + 6.0;
    let col_nama = left + 30.0;
    let col_waktu = left + 258.0;
    let col_sig = left + 378.0;
    let sig_w = right - col_sig - 6.0;
    ops.extend(op_teks(b"FTTDB", 8.5, col_no, y, "No"));
    ops.extend(op_teks(b"FTTDB", 8.5, col_nama, y, "Nama dan jabatan"));
    ops.extend(op_teks(b"FTTDB", 8.5, col_waktu, y, "Waktu (WIB)"));
    ops.extend(op_teks(b"FTTDB", 8.5, col_sig, y, "Goresan"));
    y -= 8.0;

    let row_h = 54.0_f64;
    for p in &data.penanda {
        let row_bottom = y - row_h;
        garis_datar(&mut ops, left, right, row_bottom, 0.5);
        ops.push(op_rg(0.05, 0.11, 0.21));
        ops.extend(op_teks(
            b"FTTDB",
            9.0,
            col_no,
            y - 20.0,
            &p.urutan.to_string(),
        ));
        ops.extend(op_teks(b"FTTDB", 9.0, col_nama, y - 18.0, &p.nama));
        let jab_baris = bungkus_teks(&p.jabatan, 38);
        for (j, jb) in jab_baris.iter().take(2).enumerate() {
            let jy = y - 31.0 - (j as f64) * 10.5;
            ops.extend(op_teks(b"FTTD", 8.2, col_nama, jy, jb));
        }
        ops.extend(op_teks(
            b"FTTD",
            8.2,
            col_waktu,
            y - 24.0,
            &format_wib(p.waktu),
        ));
        ops.push(op_stroke_rg(0.84, 0.86, 0.89));
        ops.push(Operation::new("w", vec![Object::Real(0.5)]));
        ops.push(op_re(col_sig, row_bottom + 4.0, sig_w, row_h - 8.0));
        ops.push(Operation::new("S", vec![]));
        gambar_goresan(
            &mut ops,
            &p.goresan,
            col_sig,
            row_bottom + 4.0,
            sig_w,
            row_h - 8.0,
            1.2,
        );
        y = row_bottom;
    }

    // Bagian pemeriksaan & QR di bagian bawah A4
    let foot_top = 176.0_f64;
    garis_datar(&mut ops, left, right, foot_top, 0.8);

    let qr_size = 96.0_f64;
    let qr_x = right - qr_size;
    let qr_y = foot_top - qr_size - 16.0;
    gambar_qr(&mut ops, &data.alamat_cek, qr_x, qr_y, qr_size);

    ops.push(op_rg(0.05, 0.11, 0.21));
    ops.extend(op_teks(
        b"FTTDB",
        9.5,
        left,
        foot_top - 20.0,
        "Pemeriksaan keutuhan dokumen",
    ));
    ops.extend(op_teks(
        b"FTTDB",
        8.2,
        left,
        foot_top - 36.0,
        "Kode pemeriksaan:",
    ));
    ops.extend(op_teks(
        b"FTTD",
        8.2,
        left + 96.0,
        foot_top - 36.0,
        &data.kode_cek,
    ));
    ops.extend(op_teks(
        b"FTTDB",
        8.2,
        left,
        foot_top - 52.0,
        "Alamat periksa:",
    ));
    let url_baris = bungkus_teks(&data.alamat_cek, 52);
    for (i, ub) in url_baris.iter().take(2).enumerate() {
        let uy = foot_top - 52.0 - (i as f64) * 11.0;
        ops.extend(op_teks(b"FTTD", 8.0, left + 96.0, uy, ub));
    }
    let ket = "Pindai QR atau buka alamat di atas untuk mencocokkan SHA-256 berkas PDF ini.";
    ops.extend(op_teks(b"FTTD", 7.8, left, foot_top - 84.0, ket));
    ops.extend(op_teks(b"FTTD", 7.5, left, 52.0, PERINGATAN_1));

    Content { operations: ops }
        .encode()
        .map_err(|_| "Gagal menyusun lembar pengesahan PDF.")
}

/// Membubuhkan goresan penanda (bila halaman > 0) dan menambahkan lembar pengesahan A4 di akhir PDF.
pub fn bubuhkan(pdf_asal: &[u8], data: &CapData) -> Result<Vec<u8>, &'static str> {
    let (mut doc, jumlah_awal) = muat_pdf(pdf_asal)?;

    let font_reg = buat_font(&mut doc, "Helvetica");
    let font_bold = buat_font(&mut doc, "Helvetica-Bold");
    let font_italic = buat_font(&mut doc, "Helvetica-Oblique");

    // 1. Bubuhkan goresan pada halaman tertentu (halaman >= 1)
    let pages = doc.get_pages();
    for (&page_num, &page_id) in &pages {
        if page_num > jumlah_awal {
            continue;
        }
        let daftar: Vec<&CapPenanda> = data
            .penanda
            .iter()
            .filter(|p| p.letak.halaman == page_num)
            .collect();
        if !daftar.is_empty() {
            pasang_cap_halaman(&mut doc, page_id, &daftar, font_reg, font_italic)?;
        }
    }

    // 2. Tambahkan lembar pengesahan A4 di akhir PDF
    let sheet_bytes = susun_lembar_pengesahan(data)?;
    let sheet_content_id = doc.add_object(Stream::new(dictionary! {}, sheet_bytes));
    let pages_id = doc
        .catalog()
        .map_err(|_| "Katalog PDF tidak ditemukan.")?
        .get(b"Pages")
        .and_then(Object::as_reference)
        .map_err(|_| "Struktur Pages PDF tidak ditemukan.")?;

    let resources = dictionary! {
        "Font" => dictionary! {
            "FTTD" => Object::Reference(font_reg),
            "FTTDB" => Object::Reference(font_bold),
            "FTTDI" => Object::Reference(font_italic),
        },
    };
    let sheet_page_id = doc.add_object(dictionary! {
        "Type" => "Page",
        "Parent" => Object::Reference(pages_id),
        "MediaBox" => vec![
            Object::Real(0.0),
            Object::Real(0.0),
            Object::Real(A4_W),
            Object::Real(A4_H),
        ],
        "Resources" => resources,
        "Contents" => Object::Reference(sheet_content_id),
    });

    let (mut kids, old_count) = {
        let pages_dict = doc
            .get_object(pages_id)
            .and_then(Object::as_dict)
            .map_err(|_| "Struktur Pages PDF tidak valid.")?;
        let kids_obj = pages_dict
            .get(b"Kids")
            .map_err(|_| "Daftar Kids PDF tidak ditemukan.")?;
        let (_, kids_resolved) = doc
            .dereference(kids_obj)
            .map_err(|_| "Referensi Kids PDF tidak valid.")?;
        let kids = kids_resolved
            .as_array()
            .map_err(|_| "Daftar Kids PDF tidak valid.")?
            .clone();
        let count = pages_dict
            .get(b"Count")
            .ok()
            .and_then(|o| doc.dereference(o).ok())
            .and_then(|(_, o)| o.as_i64().ok())
            .unwrap_or(i64::try_from(kids.len()).unwrap_or(0));
        (kids, count)
    };
    kids.push(Object::Reference(sheet_page_id));
    let pages_dict = doc
        .get_object_mut(pages_id)
        .and_then(Object::as_dict_mut)
        .map_err(|_| "Struktur Pages PDF tidak dapat diubah.")?;
    pages_dict.set("Kids", Object::Array(kids));
    pages_dict.set("Count", Object::Integer(old_count + 1));

    let mut out = Vec::new();
    doc.save_to(&mut out)
        .map_err(|_| "Gagal menyimpan PDF bertanda tangan.")?;
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn buat_pdf_uji(
        halaman: usize,
        wariskan_mediabox: bool,
        rotate: Option<i64>,
        terenkripsi: bool,
    ) -> Vec<u8> {
        let mut doc = Document::with_version("1.5");
        let pages_id = doc.new_object_id();
        let font_id = doc.add_object(dictionary! {
            "Type" => "Font",
            "Subtype" => "Type1",
            "BaseFont" => "Helvetica",
        });
        let res_id = doc.add_object(dictionary! {
            "Font" => dictionary! { "F1" => Object::Reference(font_id) },
        });
        let mut kids = Vec::new();
        for i in 0..halaman {
            let content = Content {
                operations: op_teks(b"F1", 12.0, 72.0, 720.0, &format!("Halaman uji {}", i + 1)),
            };
            let content_id = doc.add_object(Stream::new(dictionary! {}, content.encode().unwrap()));
            let mut page = dictionary! {
                "Type" => "Page",
                "Parent" => Object::Reference(pages_id),
                "Resources" => Object::Reference(res_id),
                "Contents" => Object::Reference(content_id),
            };
            if !wariskan_mediabox {
                page.set(
                    "MediaBox",
                    vec![
                        Object::Real(0.0),
                        Object::Real(0.0),
                        Object::Real(595.28),
                        Object::Real(841.89),
                    ],
                );
            }
            if let Some(deg) = rotate {
                page.set("Rotate", Object::Integer(deg));
            }
            kids.push(Object::Reference(doc.add_object(page)));
        }
        let mut pages_dict = dictionary! {
            "Type" => "Pages",
            "Kids" => Object::Array(kids),
            "Count" => Object::Integer(i64::try_from(halaman).unwrap()),
        };
        if wariskan_mediabox {
            pages_dict.set(
                "MediaBox",
                vec![
                    Object::Real(20.0),
                    Object::Real(20.0),
                    Object::Real(615.28),
                    Object::Real(861.89),
                ],
            );
        }
        doc.objects.insert(pages_id, Object::Dictionary(pages_dict));
        let catalog_id = doc.add_object(dictionary! {
            "Type" => "Catalog",
            "Pages" => Object::Reference(pages_id),
        });
        doc.trailer.set("Root", Object::Reference(catalog_id));
        if terenkripsi {
            let enc_id = doc.add_object(dictionary! {
                "Filter" => "Standard",
                "V" => Object::Integer(2),
                "R" => Object::Integer(3),
            });
            doc.trailer.set("Encrypt", Object::Reference(enc_id));
        }
        let mut bytes = Vec::new();
        doc.save_to(&mut bytes).unwrap();
        bytes
    }

    fn data_cap_uji(halaman_penanda: u32) -> CapData {
        CapData {
            kode: "TTD-0001".into(),
            judul: "Surat Keputusan Kurikulum — Uji Non-WinAnsi ✓ ★".into(),
            jenis: "sk".into(),
            rujukan: "AJ-0007".into(),
            sha256_asal: "ab".repeat(32),
            kode_cek: "0123456789abcdef0123456789abcdef".into(),
            alamat_cek:
                "https://curriculum.irsyads.com/kurikulum/cek/?k=0123456789abcdef0123456789abcdef"
                    .into(),
            penanda: vec![
                CapPenanda {
                    urutan: 1,
                    nama: "Jabatan Uji Satu".into(),
                    jabatan: "Wakil Kepala Kurikulum".into(),
                    waktu: 1_700_000_000,
                    letak: CapLetak {
                        halaman: halaman_penanda,
                        x: 0.6,
                        y: 0.7,
                        lebar: 0.3,
                    },
                    goresan: CapGoresan {
                        garis: vec![vec![[50, 500], [300, 200], [700, 800], [950, 400]]],
                        teks: String::new(),
                    },
                },
                CapPenanda {
                    urutan: 2,
                    nama: "Jabatan Uji Dua".into(),
                    jabatan: "Kepala Madrasah".into(),
                    waktu: 1_700_003_600,
                    letak: CapLetak {
                        halaman: 0,
                        x: 0.0,
                        y: 0.0,
                        lebar: 0.25,
                    },
                    goresan: CapGoresan {
                        garis: Vec::new(),
                        teks: "Kepala Madrasah".into(),
                    },
                },
            ],
        }
    }

    #[test]
    fn satu_dan_banyak_halaman_bertambah_satu() {
        for n in [1_usize, 3] {
            let asal = buat_pdf_uji(n, false, None, false);
            assert_eq!(periksa_pdf(&asal).unwrap(), u32::try_from(n).unwrap());
            let akhir = bubuhkan(&asal, &data_cap_uji(1)).unwrap();
            let ulang = Document::load_mem(&akhir).unwrap();
            assert_eq!(ulang.get_pages().len(), n + 1);
            let last_id = *ulang.get_pages().values().last().unwrap();
            let cid = ulang
                .get_object(last_id)
                .unwrap()
                .as_dict()
                .unwrap()
                .get(b"Contents")
                .unwrap()
                .as_reference()
                .unwrap();
            let stream = ulang.get_object(cid).unwrap().as_stream().unwrap();
            let text = String::from_utf8_lossy(&stream.content);
            assert!(text.contains("bukan tanda tangan tersertifikasi"));
        }
    }

    #[test]
    fn mediabox_warisan_dan_halaman_diputar() {
        for deg in [0, 90, 180, 270] {
            let asal = buat_pdf_uji(2, true, Some(deg), false);
            let akhir = bubuhkan(&asal, &data_cap_uji(2)).unwrap();
            let ulang = Document::load_mem(&akhir).unwrap();
            assert_eq!(ulang.get_pages().len(), 3, "rotate={deg}");
            let p2 = ulang.get_pages()[&2];
            assert_eq!(kotak_halaman(&ulang, p2), [20.0, 20.0, 615.28, 861.89]);
            assert_eq!(rotate_halaman(&ulang, p2), deg as i32);
        }
    }

    #[test]
    fn cropbox_dan_rujukan_larik_isi() {
        let mut doc = Document::load_mem(&buat_pdf_uji(1, false, None, false)).unwrap();
        let hal = doc.get_pages()[&1];
        let isi = doc.get_dictionary(hal).unwrap().get(b"Contents").unwrap();
        let larik = Object::Array(vec![isi.clone()]);
        let larik = doc.add_object(larik);
        let kotak = [50, 60, 450, 660].map(Object::Integer).to_vec();
        let hal_isi = doc.get_object_mut(hal).unwrap().as_dict_mut().unwrap();
        hal_isi.set("Contents", Object::Reference(larik));
        hal_isi.set("CropBox", kotak);
        let mut asal = Vec::new();
        doc.save_to(&mut asal).unwrap();
        let ulang = Document::load_mem(&bubuhkan(&asal, &data_cap_uji(1)).unwrap()).unwrap();
        let hal = ulang.get_pages()[&1];
        assert_eq!(kotak_halaman(&ulang, hal), [50.0, 60.0, 450.0, 660.0]);
        let isi = ulang.get_dictionary(hal).unwrap().get(b"Contents").unwrap();
        for o in isi.as_array().unwrap() {
            assert!(ulang.dereference(o).unwrap().1.as_stream().is_ok());
        }
    }

    #[test]
    fn pdf_bertanda_tangan_digital_ditolak() {
        let mut asal = buat_pdf_uji(1, false, None, false);
        asal.extend_from_slice(b"\n% /ByteRange [0 1 2 3]\n");
        assert!(
            periksa_pdf(&asal)
                .unwrap_err()
                .contains("bertanda tangan digital")
        );
    }

    #[test]
    fn pdf_rusak_dan_terenkripsi_ditolak_tanpa_panik() {
        assert!(periksa_pdf(b"").is_err());
        assert!(periksa_pdf(b"bukan pdf sama sekali").is_err());
        assert!(periksa_pdf(b"%PDF-1.7\nisi rusak total %%%").is_err());
        assert!(bubuhkan(b"%PDF-1.7\nrusak", &data_cap_uji(0)).is_err());

        let enkrip = buat_pdf_uji(1, false, None, true);
        assert!(periksa_pdf(&enkrip).is_err());
        assert!(bubuhkan(&enkrip, &data_cap_uji(0)).is_err());
    }

    fn dengan_katalog(ubah: impl FnOnce(&mut Document) -> (&'static str, Object)) -> Vec<u8> {
        let mut doc = Document::load_mem(&buat_pdf_uji(1, false, None, false)).unwrap();
        let (kunci, isi) = ubah(&mut doc);
        let akar = doc.trailer.get(b"Root").unwrap().as_reference().unwrap();
        doc.get_object_mut(akar)
            .unwrap()
            .as_dict_mut()
            .unwrap()
            .set(kunci, isi);
        let mut bytes = Vec::new();
        doc.save_to(&mut bytes).unwrap();
        bytes
    }

    #[test]
    fn isi_aktif_dan_lampiran_ditolak() {
        let skrip = dengan_katalog(|d| {
            let a = d.add_object(dictionary! {
                "S" => "JavaScript", "JS" => Object::string_literal("app.alert(1)"),
            });
            ("OpenAction", Object::Reference(a))
        });
        let buka_laman = dengan_katalog(|_| {
            let a = dictionary! { "S" => "URI", "URI" => Object::string_literal("https://contoh.test") };
            ("OpenAction", a.into())
        });
        let otomatis = dengan_katalog(|_| ("AA", dictionary! { "WC" => dictionary! {} }.into()));
        let formulir = dengan_katalog(|_| {
            (
                "AcroForm",
                dictionary! { "XFA" => Object::string_literal("x") }.into(),
            )
        });
        for b in [&skrip, &buka_laman, &otomatis, &formulir] {
            assert_eq!(periksa_pdf(b), Err(AKTIF));
            assert!(bubuhkan(b, &data_cap_uji(0)).is_err());
        }
        let lampiran = dengan_katalog(|d| {
            let isi = d.add_object(Stream::new(
                dictionary! { "Type" => "EmbeddedFile" },
                b"isi".to_vec(),
            ));
            let berkas = dictionary! {
                "Type" => "Filespec", "F" => Object::string_literal("a.txt"),
                "EF" => dictionary! { "F" => Object::Reference(isi) },
            };
            ("AF", vec![berkas.into()].into())
        });
        assert_eq!(periksa_pdf(&lampiran), Err(LAMPIRAN));
        // Tanda tangan di dalam aliran objek tidak tampak pada pencarian byte mentah.
        let ttd = dengan_katalog(|_| {
            let isian = dictionary! { "FT" => "Sig", "V" => dictionary! { "Type" => "Sig" } };
            (
                "AcroForm",
                dictionary! { "Fields" => vec![isian.into()] }.into(),
            )
        });
        assert_eq!(periksa_pdf(&ttd), Err(BERTANDA));
    }

    #[test]
    fn tujuan_awal_dan_tautan_biasa_diterima() {
        // Pola yang ditulis pengolah kata: buka di halaman pertama, tautan web, huruf bernama AA.
        let asal = dengan_katalog(|d| {
            let hal = d.get_pages()[&1];
            let tautan = dictionary! {
                "Type" => "Annot", "Subtype" => "Link",
                "A" => dictionary! { "S" => "URI", "URI" => Object::string_literal("https://contoh.test") },
            };
            let sumber = dictionary! { "Font" => dictionary! { "AA" => dictionary! {} } };
            let isi = d.get_object_mut(hal).unwrap().as_dict_mut().unwrap();
            isi.set("Annots", vec![tautan.into()]);
            isi.set("Resources", sumber);
            (
                "OpenAction",
                vec![Object::Reference(hal), "Fit".into()].into(),
            )
        });
        assert_eq!(periksa_pdf(&asal), Ok(1));
        assert!(bubuhkan(&asal, &data_cap_uji(1)).is_ok());
    }

    #[test]
    fn berkas_terpotong_dan_sandi_kosong_ditolak() {
        let asal = buat_pdf_uji(3, false, None, false);
        assert!(periksa_pdf(&asal[..asal.len() * 2 / 3]).is_err());
        let mut doc = Document::load_mem(&asal).unwrap();
        doc.trailer.set(
            "ID",
            vec![
                Object::string_literal("0123456789abcdef"),
                Object::string_literal("0123456789abcdef"),
            ],
        );
        let versi = lopdf::EncryptionVersion::V2 {
            document: &doc,
            owner_password: "uji",
            user_password: "",
            key_length: 128,
            permissions: lopdf::Permissions::all(),
        };
        let keadaan = lopdf::EncryptionState::try_from(versi).unwrap();
        doc.encrypt(&keadaan).unwrap();
        let mut bytes = Vec::new();
        doc.save_to(&mut bytes).unwrap();
        assert_eq!(periksa_pdf(&bytes), Err("PDF terenkripsi tidak didukung."));
    }

    #[test]
    fn huruf_luar_winansi_diganti_aman() {
        let hasil = ke_winansi("Halo — Uji ✓ مدرسة");
        assert!(hasil.starts_with(b"Halo "));
        assert!(hasil.contains(&0x97));
        assert!(hasil.contains(&b'?'));
    }
}
