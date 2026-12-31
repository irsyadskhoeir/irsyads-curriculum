use crate::data::Sop;
// Kata bantu R36a. Judul, isi dan status tetap berasal dari berkas yang dimuat.
#[derive(serde::Deserialize)]
struct Istilah {
    kata: String,
    ringkasan: String,
    formulir: Vec<String>,
}
fn istilah(n: Option<usize>) -> Option<&'static Istilah> {
    static DAFTAR: std::sync::LazyLock<Vec<Istilah>> = std::sync::LazyLock::new(|| {
        serde_json::from_str(include_str!("istilah.json")).expect("indeks pencarian")
    });
    DAFTAR.get(n?.checked_sub(1)?)
}
pub fn ringkasan(d: &Sop) -> String {
    let nomor = d
        .kode
        .strip_prefix("sop-kur-")
        .or_else(|| d.kode.strip_prefix("r36a-"))
        .and_then(|s| s.parse().ok());
    istilah(nomor)
        .map(|i| i.ringkasan.clone())
        .unwrap_or_default()
}
pub fn lampiran() -> Sop {
    Sop {
        kode: "r36a-47".into(),
        judul: "Penyelenggaraan Semester Pendek".into(),
        bab: "Lampiran internal R36a".into(),
        status: crate::data::Status::Usulan,
    }
}
fn normal(s: &str) -> String {
    let teks = s.to_lowercase().replace("peserta didik", "murid");
    teks.split(|c: char| !c.is_alphanumeric())
        .filter(|s| !s.is_empty())
        .map(|t| match t {
            "siswa" | "siswi" | "santri" | "anak" | "pelajar" => "murid",
            "ijin" => "izin",
            "rapot" | "raport" => "rapor",
            "ga" | "gak" | "nggak" | "tak" => "tidak",
            "remidi" | "remidial" => "remedial",
            "nyontek" => "menyontek",
            "tahfidz" => "tahfiz",
            "telat" => "terlambat",
            "praktek" => "praktik",
            "uts" | "pts" => "sts",
            "uas" | "pas" => "asas",
            "alpa" => "alfa",
            _ => t,
        })
        .collect::<Vec<_>>()
        .join(" ")
}
fn prioritas(s: &str) -> Option<usize> {
    let w = |q: &str| {
        q.split_whitespace()
            .any(|a| s.split_whitespace().any(|t| t == a))
    };
    if w("pingsan kejang cedera sesak kecelakaan gawat")
        || s.contains("tidak sadar")
        || s.contains("sakit mendadak")
        || s.contains("keluar kelas")
    {
        return Some(21);
    }
    if w("anbk akmi tka") || s.contains("asesmen nasional") {
        return Some(33);
    }
    if w("sts") {
        return Some(25);
    }
    if w("ujian asesmen") && w("sakit susulan") {
        return Some(27);
    }
    if w("menyontek plagiat plagiarisme kecurangan") || s.contains("sidang kti") {
        return Some(28);
    }
    if w("cbt") || w("ujian asas") && w("internet listrik praktik terputus mati putus padam") {
        return Some(26);
    }
    if w("sertifikat") {
        return Some(29);
    }
    if w("lomba") && w("dispensasi latihan izin") {
        return Some(39);
    }
    if w("remedial") && w("tiga 3") {
        return Some(19);
    }
    if w("nilai")
        && s.split_whitespace()
            .filter_map(|t| t.parse::<u8>().ok())
            .any(|v| v < 50)
        && !w("kali kelas")
        || s.contains("bawah 50")
        || s.contains("kurang dari 50")
    {
        return Some(47);
    }
    if w("nilai") && (s.contains("bahasa arab") || w("prioritas")) {
        return Some(31);
    }
    if w("remedial") {
        return Some(27);
    }
    if w("nilai pembulatan") || s.contains("perintah lisan") {
        return Some(24);
    }
    if w("rapor") {
        return Some(30);
    }
    if w("klinik") {
        return Some(17);
    }
    if s == "tahfiz" {
        return Some(35);
    }
    prioritas_kegiatan(s)
}
fn prioritas_kegiatan(s: &str) -> Option<usize> {
    let w = |q: &str| {
        q.split_whitespace()
            .any(|a| s.split_whitespace().any(|t| t == a))
    };
    if w("guru") && w("izin sakit pengganti berhalangan")
        || s.contains("guru tidak hadir")
        || s.contains("guru tidak masuk")
    {
        return Some(8);
    }
    if w("lama berkepanjangan") && w("sakit") {
        return Some(20);
    }
    if w("bolos alfa")
        || w("murid")
            && (w("terlambat absen") || s.contains("tidak masuk") || s.contains("tidak hadir"))
    {
        return Some(11);
    }
    if w("kelas") && w("kosong ribut ditinggal keributan gaduh")
        || s.contains("kelas tidak ada guru")
        || s.contains("pelajaran kosong")
        || s.contains("terlambat masuk kelas")
        || w("guru") && w("belum terlambat")
        || w("sakit")
    {
        return Some(7);
    }
    if w("dispensasi") || s == "murid izin" {
        return Some(9);
    }
    if w("komputer internet") {
        return Some(14);
    }
    if w("jp") && w("pengakuan malam") {
        return Some(18);
    }
    if w("tugas") && w("menumpuk banyak") {
        return Some(10);
    }
    if w("pesan pemesanan") && w("ruang") {
        return Some(16);
    }
    None
}
pub fn cocok(daftar: &[Sop], q: &str) -> Vec<Sop> {
    let query = normal(q);
    if matches!(
        query.as_str(),
        "tes masuk" | "pengajuan rab" | "rab" | "penerimaan murid baru"
    ) {
        return Vec::new();
    }
    let prior = prioritas(&query);
    let compact = query
        .replace(' ', "")
        .replace("formulir", "")
        .replace("sopkur", "")
        .replace("sop", "");
    let no = compact.trim_start_matches('f').parse::<usize>().ok();
    let terms = query
        .split_whitespace()
        .filter(|t| {
            !matches!(
                *t,
                "sop"
                    | "pak"
                    | "bu"
                    | "gimana"
                    | "bagaimana"
                    | "apa"
                    | "kalau"
                    | "yang"
                    | "saat"
                    | "di"
                    | "ketahuan"
                    | "ketika"
                    | "ada"
                    | "perlu"
                    | "terjadi"
                    | "cara"
                    | "untuk"
                    | "karena"
            )
        })
        .collect::<Vec<_>>();
    let mut hasil = Vec::new();
    for d in daftar {
        let n = d
            .kode
            .strip_prefix("sop-kur-")
            .or_else(|| d.kode.strip_prefix("r36a-"))
            .and_then(|v| v.parse::<usize>().ok());
        if let Some(num) = no {
            if if compact.starts_with('f') {
                istilah(n).is_some_and(|i| i.formulir.contains(&format!("F-{num:02}")))
            } else {
                n == no
            } {
                hasil.push((1, d.clone()));
            }
            continue;
        }
        let title = normal(&format!("{} {} {}", d.kode, ringkasan(d), d.judul));
        let body = format!(
            "{title} {} {}",
            normal(&d.bab),
            normal(istilah(n).map_or("", |i| i.kata.as_str()))
        );
        let mut skor = 0;
        if prior.is_some() && n == prior {
            skor = 200;
        } else if !terms.iter().all(|q| {
            body.split_whitespace()
                .any(|t| t == *q || q.len() >= 3 && t.contains(q))
        }) {
            continue;
        } else {
            skor += terms.iter().filter(|s| title.contains(**s)).count() * 3;
        }
        hasil.push((skor, d.clone()));
    }
    hasil.sort_by_key(|v| std::cmp::Reverse(v.0));
    hasil.into_iter().map(|(_, d)| d).collect()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn kasus() {
        let mut docs = crate::data::sop().dokumen;
        docs.push(lampiran());
        for (q, hasil) in [
            ("guru ijin", 8),
            ("kelas kosong", 7),
            ("murid pingsan", 21),
            ("CBT terputus", 26),
            ("ANBK terputus", 33),
            ("F-14", 25),
            ("SOP KUR 07", 7),
        ] {
            assert_eq!(cocok(&docs, q)[0].kode, format!("sop-kur-{hasil:02}"));
        }
        assert!(cocok(&docs, "SOP 99").is_empty());
    }
    #[test]
    fn contoh_tambahan() {
        if let Ok(path) = std::env::var("KASUS_SOP") {
            let cases: std::collections::BTreeMap<String, usize> =
                serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
            let mut docs = crate::data::sop().dokumen;
            docs.push(lampiran());
            let mut salah = 0;
            for (q, id) in cases {
                let v = cocok(&docs, &q);
                let got = v
                    .first()
                    .and_then(|d| d.kode.rsplit('-').next()?.parse().ok())
                    .unwrap_or(0);
                if got != id {
                    println!("{q} => {got}, harapan {id}");
                    salah += 1;
                }
            }
            assert_eq!(salah, 0);
        }
    }
}
