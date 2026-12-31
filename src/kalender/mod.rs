//! Tanggal kalender bersifat lokal madrasah (WIB), tanpa pergeseran zona pengunjung.
mod animasi;
mod ekspor;
mod hijriah;
mod pdf;
mod tampilan;

use crate::data::{self, Jenis, Kalender, Kegiatan};
use time::{Date, Duration, Month};

pub(crate) use tampilan::halaman;

const HARI: [&str; 7] = [
    "Senin", "Selasa", "Rabu", "Kamis", "Jumat", "Sabtu", "Minggu",
];

fn tanggal(s: &str) -> Option<Date> {
    let (y, m, d) = data::tanggal(s)?;
    Date::from_calendar_date(
        i32::try_from(y).ok()?,
        Month::try_from(u8::try_from(m).ok()?).ok()?,
        u8::try_from(d).ok()?,
    )
    .ok()
}

fn awal(d: Date) -> Date {
    d.replace_day(1)
        .expect("Tanggal satu tersedia di setiap bulan")
}
fn akhir(d: Date) -> Date {
    d.replace_day(d.month().length(d.year()))
        .expect("Hari terakhir bulan")
}
fn bulan(d: Date) -> String {
    data::bulan(&d.to_string())
}
fn hari(d: Date) -> &'static str {
    HARI[usize::from(d.weekday().number_days_from_monday())]
}

fn rentang_bulan(k: &Kalender) -> Vec<Date> {
    let Some(first) = k.kegiatan.first().and_then(|e| tanggal(&e.mulai)) else {
        return vec![];
    };
    let last = k
        .kegiatan
        .iter()
        .filter_map(|e| tanggal(&e.selesai))
        .max()
        .unwrap_or(first);
    std::iter::successors(Some(awal(first)), |&d| akhir(d).next_day())
        .take_while(|&d| d <= last)
        .collect()
}
fn pada(e: &Kegiatan, d: &str) -> bool {
    e.mulai.as_str() <= d && d <= e.selesai.as_str()
}
fn dalam(e: &Kegiatan, b: Date) -> bool {
    tanggal(&e.mulai).is_some_and(|m| m <= akhir(b))
        && tanggal(&e.selesai).is_some_and(|s| s >= awal(b))
}
fn kelas(j: Jenis) -> &'static str {
    match j {
        Jenis::Belajar => "belajar",
        Jenis::Penilaian => "nilai",
        Jenis::Libur => "libur",
        Jenis::Kegiatan => "lain",
    }
}
fn singkat(e: &Kegiatan, b: Date) -> String {
    let a = tanggal(&e.mulai).unwrap_or(b).max(awal(b)).day();
    let z = tanggal(&e.selesai).unwrap_or(b).min(akhir(b)).day();
    if a == z {
        format!("{a:02}")
    } else {
        format!("{a:02}–{z:02}")
    }
}
fn pekan(b: Date) -> impl Iterator<Item = Option<Date>> {
    let kosong = b.weekday().number_days_from_monday();
    let n = akhir(b).day();
    (0..(kosong + n).div_ceil(7) * 7).map(move |i| {
        (i >= kosong && i < kosong + n).then(|| b + Duration::days(i64::from(i - kosong)))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::Isi;

    fn contoh() -> Kalender {
        Kalender::baca(include_str!("../../content/kalender.json")).unwrap()
    }

    #[test]
    fn hari_pertama_dan_akhir() {
        let feb = tanggal("2028-02-01").unwrap();
        assert_eq!(pekan(feb).flatten().count(), 29);
        assert_eq!(hari(feb), "Selasa");
        assert_eq!(pekan(tanggal("2026-08-01").unwrap()).count(), 42);
        assert_eq!(pekan(tanggal("2027-02-01").unwrap()).count(), 28);
    }

    #[test]
    fn rentang_lintas_tahun_dan_bulan_tanpa_agenda() {
        let mut k = contoh();
        let mut e = Kegiatan {
            mulai: "2026-12-30".into(),
            selesai: "2027-01-02".into(),
            judul: "Contoh".into(),
            jenis: Jenis::Belajar,
            kepastian: data::Kepastian::Rencana,
            catatan: String::new(),
        };
        assert!(pada(&e, "2026-12-30") && pada(&e, "2027-01-01") && pada(&e, "2027-01-02"));
        assert!(!pada(&e, "2027-01-03"));
        let jan = tanggal("2027-01-01").unwrap();
        assert!(dalam(&e, jan));
        assert_eq!(singkat(&e, jan), "01–02");
        k.kegiatan = vec![e.clone()];
        e.mulai = "2027-03-01".into();
        e.selesai = e.mulai.clone();
        k.kegiatan.push(e);
        assert_eq!(rentang_bulan(&k).len(), 4);
        k.kegiatan.clear();
        assert_eq!(rentang_bulan(&k), [] as [Date; 0]);
    }
}
