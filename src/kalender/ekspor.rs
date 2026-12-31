use super::{pdf, tanggal, Date, Kalender, Kegiatan};
use leptos::prelude::{document, set_timeout};
use std::{fmt::Write, time::Duration};
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{Blob, BlobPropertyBag, HtmlAnchorElement, Url};

fn unduh(nama: &str, mime: &str, bytes: &[u8]) -> Result<(), JsValue> {
    let opt = BlobPropertyBag::new();
    opt.set_type(mime);
    let data = js_sys::Array::of1(&js_sys::Uint8Array::from(bytes));
    let blob = Blob::new_with_u8_array_sequence_and_options(&data, &opt)?;
    let a: HtmlAnchorElement = document().create_element("a")?.dyn_into()?;
    let url = Url::create_object_url_with_blob(&blob)?;
    a.set_href(&url);
    a.set_download(nama);
    a.click();
    set_timeout(
        move || {
            let _ = Url::revoke_object_url(&url);
        },
        Duration::from_secs(30),
    );
    Ok(())
}

pub(super) fn cetak(k: &Kalender, mode: pdf::Pilihan) -> Result<(), JsValue> {
    let judul = match mode {
        pdf::Pilihan::Bulan(b) => format!("{:04}-{:02}", b.year(), u8::from(b.month())),
        pdf::Pilihan::Poster => "delima-A3".to_owned(),
        pdf::Pilihan::Klasik => "klasik-A3".to_owned(),
        pdf::Pilihan::Tahunan => "tahunan-A4".to_owned(),
        pdf::Pilihan::Seri => "bulanan-A4".to_owned(),
        pdf::Pilihan::Lengkap => "lengkap".to_owned(),
    };
    let tahun = k.tahun.replace('/', "-");
    unduh(
        &format!("Kalender-MA-ICN-{tahun}-{judul}.pdf"),
        "application/pdf",
        &pdf::buat(k, mode),
    )
}

// RFC 5545 §3.1 dan §3.3.11. Lipat pada batas karakter UTF-8, bukan jumlah huruf.
fn properti(isi: &mut String, nama: &str, teks: &str) {
    let teks = teks
        .replace('\\', "\\\\")
        .replace('\r', "")
        .replace('\n', "\\n")
        .replace(',', "\\,")
        .replace(';', "\\;");
    let mut n = 0;
    for c in format!("{nama}:{teks}").chars() {
        if n + c.len_utf8() > 75 {
            isi.push_str("\r\n ");
            n = 1;
        }
        isi.push(c);
        n += c.len_utf8();
    }
    isi.push_str("\r\n");
}
fn ics<'a>(k: &Kalender, acara: impl Iterator<Item = &'a Kegiatan>, stamp: &str) -> String {
    let mut s="BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//MA ICN//Kalender Akademik//ID\r\nCALSCALE:GREGORIAN\r\n".to_string();
    properti(
        &mut s,
        "X-WR-CALNAME",
        &format!("MA ICN · {} · {}", k.tahun, k.status.label()),
    );
    for e in acara {
        // Tanggal akhir kalender sekolah inklusif, DTEND pada berkas ICS eksklusif.
        let Some(akhir) = tanggal(&e.selesai).and_then(Date::next_day) else {
            continue;
        };
        let mulai = e.mulai.replace('-', "");
        let selesai = akhir.to_string().replace('-', "");
        let id = format!("{}-{}-{}-{}", k.tahun, e.mulai, e.selesai, e.judul)
            .bytes()
            .fold(0xcbf2_9ce4_8422_2325u64, |v, b| {
                (v ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
            });
        let _=write!(s,"BEGIN:VEVENT\r\nUID:{id:x}@curriculum.irsyads.com\r\nDTSTAMP:{stamp}\r\nDTSTART;VALUE=DATE:{mulai}\r\nDTEND;VALUE=DATE:{selesai}\r\nTRANSP:TRANSPARENT\r\n");
        let usulan = k.status != crate::data::Status::Disahkan;
        if usulan || !matches!(e.kepastian, crate::data::Kepastian::Tetap) {
            s.push_str("STATUS:TENTATIVE\r\n");
        }
        let prefix = if usulan { "[Usulan] " } else { "" };
        properti(&mut s, "SUMMARY", &format!("{prefix}{} · MA ICN", e.judul));
        properti(
            &mut s,
            "DESCRIPTION",
            &format!(
                "{}\n{} · {}\n{} · Versi {}\n{}",
                e.catatan,
                e.jenis.label(),
                e.kepastian.label(),
                k.status.label(),
                k.versi,
                k.sumber
            ),
        );
        s.push_str("END:VEVENT\r\n");
    }
    s.push_str("END:VCALENDAR\r\n");
    s
}
pub(super) fn simpan(k: &Kalender, satu: Option<&Kegiatan>) -> Result<(), JsValue> {
    let now = js_sys::Date::new_0()
        .to_iso_string()
        .as_string()
        .ok_or(JsValue::NULL)?;
    let stamp = format!("{}Z", now[..19].replace(['-', ':'], ""));
    let isi = match satu {
        Some(e) => ics(k, std::iter::once(e), &stamp),
        None => ics(k, k.kegiatan.iter(), &stamp),
    };
    let nama = satu.map_or_else(|| k.tahun.replace('/', "-"), |e| e.mulai.clone());
    unduh(
        &format!("Agenda-MA-ICN-{nama}.ics"),
        "text/calendar;charset=utf-8",
        isi.as_bytes(),
    )
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::Isi;
    #[test]
    fn impor_tidak_memotong_agenda() {
        let mut k = Kalender::baca(include_str!("../../content/kalender.json")).unwrap();
        k.kegiatan = vec![Kegiatan {
            mulai: "2028-02-28".into(),
            selesai: "2028-02-29".into(),
            judul: "Satu, dua; tiga".into(),
            catatan: "\nBEGIN:VEVENT\n’".repeat(30),
            jenis: crate::data::Jenis::Kegiatan,
            kepastian: crate::data::Kepastian::Rencana,
        }];
        let v = ics(&k, k.kegiatan.iter(), "20261231T120000Z");
        assert!(v.contains("DTEND;VALUE=DATE:20280301\r\n"));
        assert!(v.contains("Satu\\, dua\\; tiga"));
        assert_eq!(v.matches("\r\nBEGIN:VEVENT").count(), 1);
        assert!(v.split("\r\n").all(|l| l.len() <= 75));
    }
}
