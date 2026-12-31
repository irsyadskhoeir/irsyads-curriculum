//! Tanggal pendamping berdasarkan tabel Ummulqura, tanpa mengubah agenda madrasah.
use super::{akhir, awal, Date};
use hijridate::{Gregorian, Hijri, Language};

const BULAN: [&str; 12] = [
    "Muharam",
    "Safar",
    "Rabiulawal",
    "Rabiulakhir",
    "Jumadilawal",
    "Jumadilakhir",
    "Rajab",
    "Syakban",
    "Ramadan",
    "Syawal",
    "Zulkaidah",
    "Zulhijah",
];

pub(super) fn tanggal(d: Date) -> Option<Hijri> {
    let h = Gregorian::new(d.year(), u8::from(d.month()), d.day())
        .ok()?
        .to_hijri();
    (!h.is_tabular()).then_some(h)
}
fn nama(h: Hijri) -> &'static str {
    BULAN[usize::from(h.month() - 1)]
}
fn angka(n: i32) -> String {
    n.to_string()
        .chars()
        .filter_map(|c| char::from_u32(0x660 + c.to_digit(10)?))
        .collect()
}
pub(super) fn latin(h: Hijri) -> String {
    format!("{} {} {} H", h.day(), nama(h), h.year())
}
pub(super) fn arab(h: Hijri) -> String {
    format!(
        "{}، {} {} {} هـ",
        h.day_name_in(Language::Arabic),
        angka(i32::from(h.day())),
        h.month_name_in(Language::Arabic),
        angka(h.year())
    )
}
/// Bulan Masehi bisa mencakup tiga bulan Hijriah, atau dua tahun berbeda.
pub(super) fn periode(b: Date) -> Option<(String, String)> {
    let mulai = awal(b);
    let selesai = akhir(b);
    let mut h = tanggal(mulai)?;
    let mut bulan = vec![h];
    let mut d = mulai;
    while d < selesai {
        d = d.next_day()?;
        h = tanggal(d)?;
        if h.day() == 1 {
            bulan.push(h);
        }
    }
    let mut id = Vec::new();
    let mut ar = Vec::new();
    for (i, &item) in bulan.iter().enumerate() {
        if bulan
            .get(i + 1)
            .is_none_or(|lanjut| lanjut.year() != item.year())
        {
            id.push(format!("{} {} H", nama(item), item.year()));
            ar.push(format!(
                "{} {} هـ",
                item.month_name_in(Language::Arabic),
                angka(item.year())
            ));
        } else {
            id.push(nama(item).to_owned());
            ar.push(item.month_name_in(Language::Arabic).to_owned());
        }
    }
    Some((id.join(" – "), ar.join(" – ")))
}

#[cfg(test)]
mod tests {
    use super::super::tanggal as masehi;
    use super::*;
    #[test]
    fn awal_ramadan_dan_nama_arab() {
        let h = tanggal(masehi("2025-03-01").unwrap()).unwrap();
        assert_eq!(latin(h), "1 Ramadan 1446 H");
        assert!(arab(h).contains("رمضان"));
        assert!(arab(h).contains("١٤٤٦"));
    }
    #[test]
    fn tahun_baru_tidak_menghapus_tahun_lama() {
        let (id, ar) = periode(masehi("2026-06-20").unwrap()).unwrap();
        assert_eq!(id, "Zulhijah 1447 H – Muharam 1448 H");
        assert!(ar.contains("١٤٤٧"));
        assert!(ar.contains("١٤٤٨"));
        assert!(tanggal(masehi("2200-01-01").unwrap()).is_none());
    }
}
