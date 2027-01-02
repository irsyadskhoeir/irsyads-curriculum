//! Aturan ajuan: jenis, isian, alur keputusan, dan siapa yang boleh melihatnya.
//! Pemutus mengikuti SOP. Tidak seorang pun memutus ajuannya sendiri.
use super::*;
use rules::Lookup;
use std::collections::BTreeMap;

pub type Isian = BTreeMap<String, String>;

/// Bentuk satu kolom formulir.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Bentuk {
    Teks,
    Panjang,
    Tanggal,
    Angka,
    Tautan,
    /// Id akun aktif.
    Akun,
    Pilih(&'static [&'static str]),
}
#[derive(Clone, Copy)]
pub struct Kolom {
    pub kunci: &'static str,
    pub label: &'static str,
    pub bentuk: Bentuk,
    pub wajib: bool,
}
/// Peran akun yang dipilih pada kolom `rekan`.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Rekan {
    Tidak,
    /// Rekan menyatakan bersedia, lalu ajuan diteruskan ke Wakakur.
    Bersedia,
    /// Rekan yang memutus, misalnya penanda tangan.
    Pemutus,
}
pub struct Jenis {
    pub kunci: &'static str,
    pub nama: &'static str,
    pub kelompok: &'static str,
    pub ringkas: &'static str,
    pub sop: &'static str,
    pub formulir: &'static str,
    pub kolom: &'static [Kolom],
    pub rekan: Rekan,
    /// Koordinator boleh memutus.
    pub koordinator: bool,
    /// Sesudah Wakakur, Kepala Madrasah mengesahkan.
    pub kepala: bool,
    /// Pemutus dapat menunjuk akun pelaksana, misalnya guru pengganti.
    pub tugas: bool,
    /// Catatan harian. Langsung tersimpan tanpa keputusan.
    pub catatan: bool,
}
const fn k(kunci: &'static str, label: &'static str, bentuk: Bentuk, wajib: bool) -> Kolom {
    Kolom {
        kunci,
        label,
        bentuk,
        wajib,
    }
}
const DASAR: Jenis = Jenis {
    kunci: "",
    nama: "",
    kelompok: "",
    ringkas: "",
    sop: "",
    formulir: "",
    kolom: &[],
    rekan: Rekan::Tidak,
    koordinator: false,
    kepala: false,
    tugas: false,
    catatan: false,
};
use Bentuk::{Akun, Angka, Panjang, Pilih, Tanggal, Tautan, Teks};
const MENGAJAR: &str = "Mengajar dan jadwal";
const MURID: &str = "Layanan murid";
const NILAI: &str = "Nilai dan asesmen";
const ADMIN: &str = "Surat dan administrasi";
const LAPOR: &str = "Lapor dan catat";

pub const JENIS: &[Jenis] = &[
    Jenis {
        kunci: "izin-guru",
        nama: "Izin tidak mengajar",
        kelompok: MENGAJAR,
        ringkas: "Sertakan tugas kelas. Wakakur menunjuk guru pengganti.",
        sop: "sop-kur-08",
        formulir: "F-02",
        kolom: &[
            k(
                "alasan",
                "Alasan",
                Pilih(&[
                    "Tugas madrasah",
                    "Pelatihan atau rapat",
                    "Keperluan keluarga",
                    "Sakit",
                    "Keperluan lain",
                ]),
                true,
            ),
            k("mulai", "Mulai", Tanggal, true),
            k("selesai", "Sampai", Tanggal, true),
            k("kelas", "Kelas dan jam ke-", Teks, true),
            k("bahan", "Tugas atau bahan ajar untuk kelas", Panjang, true),
            k("tautan", "Tautan bahan", Tautan, false),
        ],
        tugas: true,
        ..DASAR
    },
    Jenis {
        kunci: "tukar-jam",
        nama: "Tukar jam atau rolling mapel",
        kelompok: MENGAJAR,
        ringkas: "Rekan guru menyatakan bersedia, lalu Wakakur memutus.",
        sop: "sop-kur-03",
        formulir: "F-02",
        kolom: &[
            k("kelas", "Kelas", Teks, true),
            k("tanggal", "Tanggal asal", Tanggal, true),
            k("jam", "Mapel dan jam ke- asal", Teks, true),
            k("rekan", "Guru yang diajak bertukar", Akun, true),
            k("tanggal_ganti", "Tanggal pengganti", Tanggal, true),
            k("jam_ganti", "Mapel dan jam ke- pengganti", Teks, true),
            k("alasan", "Alasan", Panjang, true),
        ],
        rekan: Rekan::Bersedia,
        ..DASAR
    },
    Jenis {
        kunci: "ubah-jadwal",
        nama: "Perubahan jadwal tetap",
        kelompok: MENGAJAR,
        ringkas: "Usulkan slot baru yang tidak bentrok dan tidak mengurangi JP.",
        sop: "sop-kur-03",
        formulir: "F-03",
        kolom: &[
            k("kelas", "Kelas dan mapel", Teks, true),
            k("asal", "Hari dan jam sekarang", Teks, true),
            k("usul", "Hari dan jam yang diusulkan", Teks, true),
            k("mulai", "Berlaku mulai", Tanggal, true),
            k("alasan", "Alasan", Panjang, true),
        ],
        ..DASAR
    },
    Jenis {
        kunci: "ruang",
        nama: "Pesan ruang atau laboratorium",
        kelompok: MENGAJAR,
        ringkas: "Laboratorium dipesan paling lambat tiga hari sebelumnya.",
        sop: "sop-kur-12",
        formulir: "F-29",
        kolom: &[
            k("ruang", "Ruang atau laboratorium", Teks, true),
            k("tanggal", "Tanggal", Tanggal, true),
            k("jam", "Waktu pemakaian", Teks, true),
            k("kelas", "Kelas dan jumlah peserta", Teks, true),
            k(
                "keperluan",
                "Kegiatan, alat, dan bahan yang diperlukan",
                Panjang,
                true,
            ),
        ],
        koordinator: true,
        ..DASAR
    },
    Jenis {
        kunci: "klinik",
        nama: "Klinik pembelajaran",
        kelompok: MURID,
        ringkas: "Rujukan guru atau belajar pilihan pada Senin malam.",
        sop: "sop-kur-17",
        formulir: "F-30",
        kolom: &[
            k(
                "jalur",
                "Jalur",
                Pilih(&["Jalur 1 · Rujukan guru", "Jalur 2 · Belajar pilihan"]),
                true,
            ),
            k("mapel", "Mata pelajaran", Teks, true),
            k("topik", "Topik atau tujuan pembelajaran", Panjang, true),
            k("tanggal", "Tanggal layanan", Tanggal, true),
            k("kelas", "Kelas", Teks, true),
            k("murid", "Kode murid", Panjang, true),
            k("jumlah", "Jumlah murid", Angka, true),
        ],
        koordinator: true,
        tugas: true,
        ..DASAR
    },
    Jenis {
        kunci: "susulan",
        nama: "Asesmen susulan",
        kelompok: MURID,
        ringkas: "Untuk murid yang belum mengikuti asesmen utama.",
        sop: "sop-kur-27",
        formulir: "F-07",
        kolom: &[
            k("mapel", "Mapel dan jenis asesmen", Teks, true),
            k("tanggal", "Tanggal asesmen utama", Tanggal, true),
            k("usul", "Usulan tanggal susulan", Tanggal, true),
            k("murid", "Kode murid dan kelas", Panjang, true),
            k("alasan", "Dasar ketidakhadiran", Panjang, true),
        ],
        ..DASAR
    },
    Jenis {
        kunci: "remedial",
        nama: "Remedial atau pengayaan",
        kelompok: MURID,
        ringkas: "Jadwalkan pembelajaran ulang atau pendalaman.",
        sop: "sop-kur-27",
        formulir: "F-25",
        kolom: &[
            k("bentuk", "Bentuk", Pilih(&["Remedial", "Pengayaan"]), true),
            k("mapel", "Mata pelajaran", Teks, true),
            k("topik", "Tujuan pembelajaran", Panjang, true),
            k("tanggal", "Tanggal pelaksanaan", Tanggal, true),
            k("jam", "Waktu dan ruang", Teks, true),
            k("murid", "Kode murid dan kelas", Panjang, true),
        ],
        ..DASAR
    },
    Jenis {
        kunci: "dispensasi",
        nama: "Izin dan dispensasi",
        kelompok: MURID,
        ringkas: "Lomba, kegiatan, atau tugas. Ajukan paling lambat H-3.",
        sop: "sop-kur-09",
        formulir: "F-16",
        kolom: &[
            k(
                "untuk",
                "Untuk",
                Pilih(&["Murid", "Guru", "Guru dan murid"]),
                true,
            ),
            k("kegiatan", "Kegiatan dan penyelenggara", Teks, true),
            k("mulai", "Mulai", Tanggal, true),
            k("selesai", "Sampai", Tanggal, true),
            k("peserta", "Kode peserta dan kelas", Panjang, true),
            k("tautan", "Tautan undangan atau surat tugas", Tautan, true),
        ],
        kepala: true,
        ..DASAR
    },
    Jenis {
        kunci: "latihan",
        nama: "Izin latihan lomba berkala",
        kelompok: MURID,
        ringkas: "Untuk latihan rutin sebelum lomba.",
        sop: "sop-kur-39",
        formulir: "F-16",
        kolom: &[
            k("lomba", "Lomba dan penyelenggara", Teks, true),
            k("mulai", "Latihan mulai", Tanggal, true),
            k("selesai", "Latihan berakhir", Tanggal, true),
            k("jadwal", "Hari, jam, dan tempat latihan", Panjang, true),
            k("peserta", "Kode murid dan kelas", Panjang, true),
            k("target", "Target capaian", Panjang, true),
        ],
        kepala: true,
        ..DASAR
    },
    Jenis {
        kunci: "panggil-murid",
        nama: "Pemanggilan murid",
        kelompok: MURID,
        ringkas: "Diperiksa koordinator atau Wakakur. Tidak berlaku saat asesmen.",
        sop: "sop-kur-21",
        formulir: "F-31",
        kolom: &[
            k("murid", "Kode murid dan kelas", Teks, true),
            k("tanggal", "Tanggal", Tanggal, true),
            k("jam", "Jam dan perkiraan lama", Teks, true),
            k("ruang", "Ruang tujuan", Teks, true),
            k("keperluan", "Keperluan", Panjang, true),
        ],
        koordinator: true,
        ..DASAR
    },
    Jenis {
        kunci: "koreksi-nilai",
        nama: "Perbaikan nilai",
        kelompok: NILAI,
        ringkas: "Jelaskan letak kekeliruan. Jangan menulis nama murid.",
        sop: "sop-kur-24",
        formulir: "F-11",
        kolom: &[
            k("mapel", "Mapel, kelas, dan periode", Teks, true),
            k("murid", "Kode kasus atau kode murid", Teks, true),
            k("alasan", "Kekeliruan dan perbaikannya", Panjang, true),
            k("tautan", "Tautan bukti", Tautan, true),
        ],
        ..DASAR
    },
    Jenis {
        kunci: "telaah-soal",
        nama: "Telaah soal asesmen",
        kelompok: NILAI,
        ringkas: "Minta rekan MGMP menelaah kisi-kisi dan naskah.",
        sop: "sop-kur-23",
        formulir: "F-06",
        kolom: &[
            k("mapel", "Mapel, kelas, dan jenis asesmen", Teks, true),
            k("rekan", "Penelaah", Akun, true),
            k("tenggat", "Diperlukan paling lambat", Tanggal, true),
            k(
                "tautan",
                "Tautan naskah dengan akses terbatas",
                Tautan,
                true,
            ),
            k("catatan", "Hal yang perlu diperhatikan", Panjang, false),
        ],
        rekan: Rekan::Pemutus,
        ..DASAR
    },
    Jenis {
        kunci: "perangkat",
        nama: "Pengesahan perangkat ajar",
        kelompok: ADMIN,
        ringkas: "Buku Kerja 1 dan 2 diperiksa Wakakur, lalu disahkan Kepala.",
        sop: "sop-kur-02",
        formulir: "F-01",
        kolom: &[
            k("mapel", "Mapel dan kelas", Teks, true),
            k("periode", "Semester dan tahun pelajaran", Teks, true),
            k("tautan", "Tautan dokumen", Tautan, true),
            k("kelengkapan", "Komponen yang disiapkan", Panjang, false),
            k("catatan", "Keterangan", Panjang, false),
        ],
        kepala: true,
        ..DASAR
    },
    Jenis {
        kunci: "hasil-ajar",
        nama: "Buku Kerja 3 · Proses dan asesmen",
        kelompok: ADMIN,
        ringkas: "Sampaikan ringkasan pembelajaran dan tindak lanjut tanpa data per murid.",
        sop: "sop-kur-23",
        kolom: &[
            k("mapel", "Mapel dan kelas", Teks, true),
            k("periode", "Semester dan tahun pelajaran", Teks, true),
            k("proses", "Pelaksanaan pembelajaran", Panjang, true),
            k("hasil", "Capaian kelas secara umum", Panjang, true),
            k(
                "lanjut",
                "Susulan, remedial, atau pengayaan",
                Panjang,
                false,
            ),
            k("tautan", "Tautan laporan terbatas", Tautan, false),
        ],
        ..DASAR
    },
    Jenis {
        kunci: "evaluasi-diri",
        nama: "Buku Kerja 4 · Evaluasi diri",
        kelompok: ADMIN,
        ringkas: "Catat refleksi dan rencana perbaikan untuk pembinaan berikutnya.",
        sop: "sop-kur-43",
        kolom: &[
            k("mapel", "Mapel dan kelas", Teks, true),
            k("periode", "Semester dan tahun pelajaran", Teks, true),
            k("refleksi", "Evaluasi diri", Panjang, true),
            k("lanjut", "Rencana tindak lanjut", Panjang, true),
            k("tenggat", "Target penyelesaian", Tanggal, false),
            k("tautan", "Tautan portofolio terbatas", Tautan, false),
        ],
        catatan: true,
        ..DASAR
    },
    Jenis {
        kunci: "tanda-tangan",
        nama: "Permintaan tanda tangan",
        kelompok: ADMIN,
        ringkas: "Kirim dokumen kepada penanda tangan dan pantau statusnya.",
        sop: "",
        formulir: "",
        kolom: &[
            k("dokumen", "Nama dokumen", Teks, true),
            k("rekan", "Penanda tangan", Akun, true),
            k("tautan", "Tautan dokumen", Tautan, true),
            k("tenggat", "Diperlukan paling lambat", Tanggal, true),
            k("catatan", "Bagian yang ditandatangani", Panjang, false),
        ],
        rekan: Rekan::Pemutus,
        ..DASAR
    },
    Jenis {
        kunci: "akses-buku",
        nama: "Izin membaca buku pustaka",
        kelompok: ADMIN,
        ringkas: "Persetujuan tidak langsung membuka akses. Admin menetapkannya di Pustaka dan Google Drive.",
        sop: "",
        formulir: "",
        kolom: &[
            k(
                "buku",
                "Buku",
                Pilih(&[
                    "Buku I",
                    "Buku II",
                    "Buku III",
                    "Buku IV",
                    "Buku V",
                    "Buku VI",
                    "Buku Terpadu I–VI",
                ]),
                true,
            ),
            k("keperluan", "Keperluan membaca", Panjang, true),
        ],
        ..DASAR
    },
    Jenis {
        kunci: "surat",
        nama: "Permohonan surat",
        kelompok: ADMIN,
        ringkas: "Surat izin, tugas, keterangan, undangan, atau rekomendasi.",
        sop: "",
        formulir: "",
        kolom: &[
            k(
                "macam",
                "Jenis surat",
                Pilih(&[
                    "Surat izin",
                    "Surat tugas",
                    "Surat keterangan",
                    "Surat undangan",
                    "Surat rekomendasi",
                    "Surat lain",
                ]),
                true,
            ),
            k("keperluan", "Keperluan dan isi pokok", Panjang, true),
            k("tujuan", "Ditujukan kepada", Teks, true),
            k("tenggat", "Diperlukan paling lambat", Tanggal, true),
            k("tautan", "Tautan pendukung", Tautan, false),
        ],
        kepala: true,
        ..DASAR
    },
    Jenis {
        kunci: "kegiatan",
        nama: "Kegiatan luar kelas atau kokurikuler",
        kelompok: ADMIN,
        ringkas: "Proposal ditelaah Wakakur dan disahkan Kepala.",
        sop: "sop-kur-13",
        formulir: "",
        kolom: &[
            k("kegiatan", "Nama kegiatan", Teks, true),
            k("mulai", "Mulai", Tanggal, true),
            k("selesai", "Sampai", Tanggal, true),
            k("lokasi", "Lokasi dan kelas", Teks, true),
            k("tujuan", "Tujuan pembelajaran", Panjang, true),
            k("risiko", "Pendamping dan pengelolaan risiko", Panjang, true),
            k("tautan", "Tautan proposal", Tautan, false),
        ],
        kepala: true,
        ..DASAR
    },
    Jenis {
        kunci: "serah-terima",
        nama: "Serah terima tugas",
        kelompok: ADMIN,
        ringkas: "Penerima menyatakan bersedia, lalu Wakakur memeriksa.",
        sop: "sop-kur-46",
        formulir: "F-24",
        kolom: &[
            k("tugas", "Tugas atau jabatan", Teks, true),
            k("rekan", "Penerima", Akun, true),
            k("tanggal", "Tanggal serah terima", Tanggal, true),
            k(
                "daftar",
                "Dokumen, akses, dan pekerjaan terbuka",
                Panjang,
                true,
            ),
        ],
        rekan: Rekan::Bersedia,
        ..DASAR
    },
    Jenis {
        kunci: "lapor",
        nama: "Lapor kejadian",
        kelompok: LAPOR,
        ringkas: "Kelas kosong, gangguan CBT, internet, atau sarana.",
        sop: "sop-kur-07",
        formulir: "F-14",
        kolom: &[
            k(
                "macam",
                "Kejadian",
                Pilih(&[
                    "Kelas kosong",
                    "Gangguan CBT",
                    "Internet bermasalah",
                    "Jadwal bentrok",
                    "Sarana rusak",
                    "Kejadian lain",
                ]),
                true,
            ),
            k("tanggal", "Tanggal", Tanggal, true),
            k("tempat", "Tempat dan jam", Teks, true),
            k("uraian", "Apa yang terjadi", Panjang, true),
        ],
        koordinator: true,
        ..DASAR
    },
    Jenis {
        kunci: "jurnal",
        nama: "Jurnal mengajar",
        kelompok: LAPOR,
        ringkas: "Catat pembelajaran atau jam pengganti.",
        sop: "sop-kur-06",
        formulir: "F-02",
        kolom: &[
            k("tanggal", "Tanggal", Tanggal, true),
            k("kelas", "Kelas, mapel, dan jam ke-", Teks, true),
            k(
                "sesi",
                "Jenis pertemuan",
                Pilih(&["Reguler", "Pengganti"]),
                false,
            ),
            k("tujuan", "Tujuan pembelajaran", Panjang, false),
            k("materi", "Materi dan kegiatan", Panjang, true),
            k("hadir", "Jumlah murid hadir", Angka, false),
            k("refleksi", "Refleksi pembelajaran", Panjang, false),
            k("lanjut", "Kendala dan tindak lanjut", Panjang, false),
        ],
        catatan: true,
        ..DASAR
    },
    Jenis {
        kunci: "piket",
        nama: "Catatan guru piket",
        kelompok: LAPOR,
        ringkas: "Rekap kelas kosong, pengganti, dan kejadian hari ini.",
        sop: "sop-kur-07",
        formulir: "F-02",
        kolom: &[
            k("tanggal", "Tanggal", Tanggal, true),
            k(
                "uraian",
                "Kelas kosong, pengganti, dan kejadian",
                Panjang,
                true,
            ),
            k("lanjut", "Hal yang perlu ditindaklanjuti", Panjang, false),
        ],
        catatan: true,
        ..DASAR
    },
];

pub const MENUNGGU_REKAN: &str = "Menunggu rekan";
pub const DIAJUKAN: &str = "Diajukan";
pub const MENUNGGU_KEPALA: &str = "Menunggu Kepala";
pub const REVISI: &str = "Perlu revisi";
pub const DISETUJUI: &str = "Disetujui";
pub const DITOLAK: &str = "Ditolak";
pub const DIBATALKAN: &str = "Dibatalkan";
pub const TERCATAT: &str = "Tercatat";

#[derive(Serialize, Deserialize, Clone)]
pub struct Ajuan {
    pub id: i64,
    pub kode: String,
    pub jenis: String,
    pub tahap: String,
    pub isi: Isian,
    pub pengaju: i64,
    /// Peran saat mengajukan, supaya ajuan Wakakur diputus oleh Kepala.
    pub peran: String,
    pub rekan: Option<i64>,
    pub tugas: Option<i64>,
    pub dibuat: i64,
    pub diubah: i64,
    pub revisi: i64,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Baru {
    pub jenis: String,
    pub isi: Isian,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Aksi {
    pub aksi: String,
    pub revisi: i64,
    #[serde(default)]
    pub catatan: String,
    pub isi: Option<Isian>,
    pub tugas: Option<i64>,
}
pub fn jenis(kunci: &str) -> Result<&'static Jenis> {
    JENIS
        .iter()
        .find(|j| j.kunci == kunci)
        .ok_or(bad("Jenis ajuan tidak dikenal."))
}
/// Katalog untuk tampilan. Server menjadi satu-satunya sumber jenis dan kolom.
pub fn katalog() -> Value {
    json!(
        JENIS
            .iter()
            .map(|j| {
                let kolom = j
                    .kolom
                    .iter()
                    .map(|c| {
                        let (bentuk, pilihan): (_, &[&str]) = match c.bentuk {
                            Teks => ("teks", &[]),
                            Panjang => ("panjang", &[]),
                            Tanggal => ("tanggal", &[]),
                            Angka => ("angka", &[]),
                            Tautan => ("tautan", &[]),
                            Akun => ("akun", &[]),
                            Pilih(p) => ("pilih", p),
                        };
                        json!({"kunci":c.kunci,"label":c.label,"bentuk":bentuk,"pilihan":pilihan,"wajib":c.wajib})
                    })
                    .collect::<Vec<_>>();
                json!({"kunci":j.kunci,"nama":j.nama,"kelompok":j.kelompok,"ringkas":j.ringkas,"sop":j.sop,"formulir":j.formulir,"catatan":j.catatan,"tugas":j.tugas,"kolom":kolom})
            })
            .collect::<Vec<_>>()
    )
}
fn rapikan(s: &str, batas: usize) -> Result<String> {
    let s = s.trim();
    if s.chars().count() > batas || s.chars().any(|c| c.is_control() && c != '\n' && c != '\r') {
        return Err(bad(
            "Isian terlalu panjang atau memuat karakter yang tidak didukung.",
        ));
    }
    Ok(s.into())
}
/// Memeriksa isian terhadap kolom jenisnya, lalu mengembalikan akun rekan bila ada.
pub(super) fn periksa(
    db: &impl Lookup,
    u: &User,
    j: &Jenis,
    mentah: &Isian,
    lengkap: bool,
) -> Result<(Isian, Option<i64>)> {
    if mentah
        .keys()
        .any(|x| !j.kolom.iter().any(|c| c.kunci == x.as_str()))
    {
        return Err(bad("Formulir memuat isian yang tidak dikenal."));
    }
    let mut isi = Isian::new();
    let mut rekan = None;
    for c in j.kolom {
        let batas = if c.bentuk == Panjang { 2000 } else { 300 };
        let v = rapikan(mentah.get(c.kunci).map_or("", String::as_str), batas)?;
        if v.is_empty() {
            if lengkap && c.wajib {
                return Err(bad("Lengkapi semua isian yang wajib."));
            }
            continue;
        }
        match c.bentuk {
            Tanggal => {
                let format = time::macros::format_description!("[year]-[month]-[day]");
                if v.len() != 10 || time::Date::parse(&v, format).is_err() {
                    return Err(bad("Tanggal tidak valid."));
                }
            }
            Angka => {
                if !v.parse::<u32>().is_ok_and(|n| n <= 2000) {
                    return Err(bad("Isi jumlah dengan angka 0 sampai 2000."));
                }
            }
            Tautan => {
                if !v.starts_with("https://") || v.contains(char::is_whitespace) {
                    return Err(bad("Tautan harus diawali https:// dan tanpa spasi."));
                }
            }
            Pilih(p) if !p.contains(&v.as_str()) => {
                return Err(bad("Pilihan tidak tersedia."));
            }
            Akun => {
                let id = v.parse().map_err(|_| bad("Pilih akun rekan."))?;
                if id == u.id {
                    return Err(bad("Pilih akun selain akun Anda sendiri."));
                }
                db.active_role(id)?.ok_or(bad("Akun rekan tidak aktif."))?;
                rekan = Some(id);
            }
            _ => {}
        }
        isi.insert(c.kunci.into(), v);
    }
    if let (Some(a), Some(b)) = (isi.get("mulai"), isi.get("selesai"))
        && b < a
    {
        return Err(bad("Tanggal berakhir tidak boleh sebelum tanggal mulai."));
    }
    Ok((isi, rekan))
}
fn awal(j: &Jenis) -> &'static str {
    match (j.catatan, j.rekan) {
        (true, _) => TERCATAT,
        (_, Rekan::Tidak) => DIAJUKAN,
        _ => MENUNGGU_REKAN,
    }
}
pub fn buat(db: &impl Lookup, u: &User, b: &Baru, id: i64, waktu: i64) -> Result<Ajuan> {
    let j = jenis(&b.jenis)?;
    let (isi, rekan) = periksa(db, u, j, &b.isi, true)?;
    Ok(Ajuan {
        id,
        kode: format!("AJ-{id:04}"),
        jenis: b.jenis.clone(),
        tahap: awal(j).into(),
        isi,
        pengaju: u.id,
        peran: u.role.clone(),
        rekan,
        tugas: None,
        dibuat: waktu,
        diubah: waktu,
        revisi: 1,
    })
}
fn dari_pengelola(a: &Ajuan) -> bool {
    matches!(a.peran.as_str(), "wakakur" | "admin")
}
/// Yang bukan pihak terkait diberi jawaban "tidak ditemukan", supaya isinya tidak bocor.
pub fn boleh_lihat(u: &User, a: &Ajuan) -> bool {
    a.pengaju == u.id
        || a.rekan == Some(u.id)
        || a.tugas == Some(u.id)
        || u.manager()
        || u.head()
        || (u.role == "koordinator" && jenis(&a.jenis).is_ok_and(|j| j.koordinator))
}
fn memutus(u: &User, a: &Ajuan, j: &Jenis) -> bool {
    if u.id == a.pengaju {
        return false;
    }
    match a.tahap.as_str() {
        MENUNGGU_REKAN => a.rekan == Some(u.id),
        DIAJUKAN => {
            u.manager()
                || (j.koordinator && u.role == "koordinator")
                || (u.head() && dari_pengelola(a))
        }
        MENUNGGU_KEPALA => u.head(),
        _ => false,
    }
}
/// Tindakan yang tersedia bagi pengguna. Dipakai tampilan dan diperiksa lagi saat menyimpan.
pub fn tindakan(u: &User, a: &Ajuan) -> Vec<&'static str> {
    let Ok(j) = jenis(&a.jenis) else {
        return vec![];
    };
    let mut v = vec![];
    if memutus(u, a, j) {
        v.extend(["setuju", "revisi", "tolak"]);
    }
    if u.id == a.pengaju {
        if a.tahap == REVISI || a.tahap == TERCATAT {
            v.push("simpan");
        }
        if [MENUNGGU_REKAN, DIAJUKAN, MENUNGGU_KEPALA, REVISI].contains(&a.tahap.as_str()) {
            v.push("batal");
        }
    }
    if boleh_lihat(u, a) {
        v.push("komentar");
    }
    v
}
pub struct Hasil {
    pub ajuan: Ajuan,
    pub label: &'static str,
    pub catatan: String,
}
pub fn ubah(db: &impl Lookup, u: &User, lama: &Ajuan, b: &Aksi, waktu: i64) -> Result<Hasil> {
    if !boleh_lihat(u, lama) {
        return Err(ABSENT);
    }
    if b.revisi != lama.revisi {
        return Err(CONFLICT);
    }
    if !tindakan(u, lama).contains(&b.aksi.as_str()) {
        return Err(FORBID);
    }
    let j = jenis(&lama.jenis)?;
    let catatan = rapikan(&b.catatan, 1500)?;
    if b.aksi != "simpan" && b.isi.is_some() || b.aksi != "setuju" && b.tugas.is_some() {
        return Err(bad("Isian tidak sesuai tindakan."));
    }
    let mut a = lama.clone();
    let label = match b.aksi.as_str() {
        "komentar" | "tolak" | "revisi" if catatan.is_empty() => {
            return Err(bad("Tuliskan catatan atau alasannya."));
        }
        "komentar" => "Mengomentari",
        "simpan" => {
            let isi = b.isi.as_ref().ok_or(bad("Isian belum tersedia."))?;
            (a.isi, a.rekan) = periksa(db, u, j, isi, true)?;
            a.tahap = awal(j).into();
            a.tugas = None;
            // Peran dapat berubah sejak ajuan pertama dikirim.
            a.peran.clone_from(&u.role);
            if j.catatan {
                "Memperbarui catatan"
            } else {
                "Mengajukan ulang"
            }
        }
        "batal" => {
            a.tahap = DIBATALKAN.into();
            "Membatalkan"
        }
        "tolak" => {
            a.tahap = DITOLAK.into();
            "Menolak"
        }
        "revisi" => {
            a.tahap = REVISI.into();
            "Meminta revisi"
        }
        "setuju" => {
            if let Some(id) = b.tugas {
                if !j.tugas || lama.tahap != DIAJUKAN || id == a.pengaju {
                    return Err(bad("Akun pelaksana tidak dapat dipilih di sini."));
                }
                db.active_role(id)?
                    .ok_or(bad("Akun pelaksana tidak aktif."))?;
                a.tugas = Some(id);
            }
            let rekan = lama.tahap == MENUNGGU_REKAN;
            let (tahap, label) = if rekan && j.rekan == Rekan::Bersedia {
                (DIAJUKAN, "Menyatakan bersedia")
            } else if !rekan && j.kepala && !u.head() && a.peran != "kepala" {
                (MENUNGGU_KEPALA, "Meneruskan ke Kepala")
            } else {
                (DISETUJUI, "Menyetujui")
            };
            a.tahap = tahap.into();
            label
        }
        _ => return Err(FORBID),
    };
    if b.aksi != "komentar" {
        a.revisi += 1;
        a.diubah = waktu;
    }
    Ok(Hasil {
        ajuan: a,
        label,
        catatan,
    })
}
/// Tujuan pesan WhatsApp dan email. Hanya admin yang mengubahnya.
#[derive(Serialize, Deserialize, Default, Clone)]
#[serde(default, deny_unknown_fields)]
pub struct Kontak {
    pub wa: String,
    pub email: String,
}
pub fn kontak(u: &User, k: &Kontak) -> Result<Kontak> {
    if !u.admin() {
        return Err(FORBID);
    }
    Ok(Kontak {
        wa: nomor_wa(&k.wa)?,
        email: surel(&k.email)?,
    })
}
/// Ajuan beserta tindakan yang tersedia bagi pengguna.
pub fn baris(u: &User, a: &Ajuan) -> Value {
    let mut v = json!(a);
    v["boleh"] = json!(tindakan(u, a));
    v
}
pub fn peristiwa(u: &User, a: &Ajuan, label: &str, catatan: &str, waktu: i64) -> Value {
    json!({"nama":u.name,"peran":u.role,"tindakan":label,"catatan":catatan,"tahap":a.tahap,"revisi":a.revisi,"waktu":waktu,"isi":a.isi})
}
/// Nomor WhatsApp tujuan dalam format internasional tanpa tanda tambah.
pub fn nomor_wa(s: &str) -> Result<String> {
    let salah = || bad("Nomor WhatsApp tidak valid. Contoh: 628 diikuti nomor.");
    if s.trim().is_empty() {
        return Ok(String::new());
    }
    if s.chars()
        .any(|c| !c.is_ascii_digit() && !" +-().".contains(c))
    {
        return Err(salah());
    }
    let n: String = s.chars().filter(char::is_ascii_digit).collect();
    let n = n.strip_prefix('0').map_or(n.clone(), |x| format!("62{x}"));
    if (9..=15).contains(&n.len()) && !n.starts_with('0') {
        Ok(n)
    } else {
        Err(salah())
    }
}
pub fn surel(s: &str) -> Result<String> {
    let s = s.trim();
    let sah = s.split_once('@').is_some_and(|(a, b)| {
        !a.is_empty()
            && b.contains('.')
            && !b.starts_with('.')
            && !b.ends_with('.')
            && s.len() <= 254
            && s.bytes()
                .all(|c| c.is_ascii_alphanumeric() || b"@._+-".contains(&c))
            && !b.contains('@')
    });
    if s.is_empty() || sah {
        Ok(s.into())
    } else {
        Err(bad("Alamat email tidak valid."))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    struct Db;
    impl Lookup for Db {
        fn program_exists(&self, _: i64) -> Result<bool> {
            Ok(false)
        }
        fn active_role(&self, id: i64) -> Result<Option<String>> {
            Ok((id < 90).then(|| "guru".into()))
        }
    }
    fn orang(id: i64, role: &str) -> User {
        User {
            id,
            username: format!("uji{id}"),
            name: format!("Uji {id}"),
            role: role.into(),
            active: true,
            must_change: false,
            revision: 1,
        }
    }
    fn contoh(kunci: &str) -> Baru {
        let isi = jenis(kunci)
            .ok()
            .unwrap()
            .kolom
            .iter()
            .map(|c| {
                let v = match c.bentuk {
                    Teks | Panjang => "Contoh",
                    Tanggal => "2027-01-11",
                    Angka => "12",
                    Tautan => "https://contoh.example/berkas",
                    Akun => "2",
                    Pilih(p) => p[0],
                };
                (c.kunci.to_owned(), v.to_owned())
            })
            .collect();
        Baru {
            jenis: kunci.into(),
            isi,
        }
    }
    fn aksi(a: &Ajuan, nama: &str) -> Aksi {
        Aksi {
            aksi: nama.into(),
            revisi: a.revisi,
            catatan: "Alasan uji".into(),
            isi: None,
            tugas: None,
        }
    }
    fn baru(kunci: &str, u: &User) -> Ajuan {
        buat(&Db, u, &contoh(kunci), 7, 100).ok().unwrap()
    }
    fn jalan(u: &User, a: &Ajuan, nama: &str) -> std::result::Result<Ajuan, u16> {
        ubah(&Db, u, a, &aksi(a, nama), 200)
            .map(|h| h.ajuan)
            .map_err(|e| e.0.as_u16())
    }
    #[test]
    fn katalog_lengkap_dan_unik() {
        let sop = include_str!("../content/sop.json");
        for (i, j) in JENIS.iter().enumerate() {
            assert!(
                !JENIS[..i].iter().any(|x| x.kunci == j.kunci),
                "{}",
                j.kunci
            );
            assert!(j.sop.is_empty() || sop.contains(&format!("\"{}\"", j.sop)));
            for (n, c) in j.kolom.iter().enumerate() {
                assert!(!j.kolom[..n].iter().any(|x| x.kunci == c.kunci));
            }
            let akun = j.kolom.iter().filter(|c| c.bentuk == Akun).count();
            assert_eq!(akun, usize::from(j.rekan != Rekan::Tidak), "{}", j.kunci);
            baru(j.kunci, &orang(1, "guru"));
        }
        assert_eq!(katalog().as_array().unwrap().len(), JENIS.len());
    }
    #[test]
    fn tukar_jam_lewat_rekan_lalu_wakakur() {
        let (guru, rekan, lain, waka) = (
            orang(1, "guru"),
            orang(2, "guru"),
            orang(3, "guru"),
            orang(4, "wakakur"),
        );
        let a = baru("tukar-jam", &guru);
        assert_eq!(a.tahap, MENUNGGU_REKAN);
        assert_eq!(jalan(&lain, &a, "setuju").err(), Some(404));
        assert_eq!(jalan(&waka, &a, "setuju").err(), Some(403));
        assert_eq!(jalan(&guru, &a, "setuju").err(), Some(403));
        let b = jalan(&rekan, &a, "setuju").unwrap();
        assert_eq!((b.tahap.as_str(), b.revisi), (DIAJUKAN, 2));
        assert_eq!(jalan(&rekan, &b, "setuju").err(), Some(403));
        assert_eq!(jalan(&waka, &a, "tolak").err(), Some(403));
        let c = jalan(&waka, &b, "setuju").unwrap();
        assert_eq!(c.tahap, DISETUJUI);
        assert_eq!(jalan(&guru, &c, "batal").err(), Some(403));
    }
    #[test]
    fn dispensasi_disahkan_kepala() {
        let (guru, waka, kepala) = (orang(1, "guru"), orang(4, "wakakur"), orang(5, "kepala"));
        let a = baru("dispensasi", &guru);
        assert_eq!(jalan(&kepala, &a, "setuju").err(), Some(403));
        let b = jalan(&waka, &a, "setuju").unwrap();
        assert_eq!(b.tahap, MENUNGGU_KEPALA);
        assert_eq!(jalan(&waka, &b, "setuju").err(), Some(403));
        assert_eq!(jalan(&kepala, &b, "setuju").unwrap().tahap, DISETUJUI);
    }
    #[test]
    fn tidak_memutus_ajuan_sendiri() {
        let (waka, kepala) = (orang(4, "wakakur"), orang(5, "kepala"));
        let a = baru("izin-guru", &waka);
        assert_eq!(jalan(&waka, &a, "setuju").err(), Some(403));
        assert_eq!(jalan(&kepala, &a, "setuju").unwrap().tahap, DISETUJUI);
        let k = baru("klinik", &orang(6, "koordinator"));
        assert_eq!(
            jalan(&orang(6, "koordinator"), &k, "setuju").err(),
            Some(403)
        );
        assert!(jalan(&orang(7, "koordinator"), &k, "setuju").is_ok());
    }
    #[test]
    fn ajuan_kepala_tetap_dapat_diputus() {
        let kepala = orang(5, "kepala");
        let a = baru("surat", &kepala);
        let b = jalan(&orang(4, "wakakur"), &a, "setuju").unwrap();
        // Hanya ada satu Kepala. Ajuannya tidak boleh terhenti menunggu dirinya sendiri.
        assert_eq!(b.tahap, DISETUJUI);
    }
    #[test]
    fn revisi_mengulang_alur() {
        let (guru, rekan) = (orang(1, "guru"), orang(2, "guru"));
        let a = baru("tukar-jam", &guru);
        let b = jalan(&rekan, &a, "revisi").unwrap();
        assert_eq!(b.tahap, REVISI);
        let mut x = aksi(&b, "simpan");
        x.isi = Some(contoh("tukar-jam").isi);
        let c = ubah(&Db, &guru, &b, &x, 300).ok().unwrap().ajuan;
        assert_eq!(c.tahap, MENUNGGU_REKAN);
        assert_eq!(
            ubah(&Db, &guru, &c, &x, 300).err().map(|e| e.0.as_u16()),
            Some(409)
        );
    }
    #[test]
    fn isian_diperiksa() {
        let u = orang(1, "guru");
        for (kunci, kolom, nilai) in [
            ("izin-guru", "alasan", "Pilihan palsu"),
            ("izin-guru", "mulai", "2027-02-31"),
            ("izin-guru", "selesai", "2027-01-10"),
            ("izin-guru", "tautan", "javascript:alert(1)"),
            ("izin-guru", "kelas", " "),
            ("izin-guru", "asing", "x"),
            ("tukar-jam", "rekan", "1"),
            ("tukar-jam", "rekan", "99"),
            ("klinik", "jumlah", "-1"),
        ] {
            let mut b = contoh(kunci);
            b.isi.insert(kolom.into(), nilai.into());
            assert!(buat(&Db, &u, &b, 1, 1).is_err(), "{kunci} {kolom} {nilai}");
        }
    }
    #[test]
    fn penugasan_hanya_oleh_pemutus() {
        let (guru, waka) = (orang(1, "guru"), orang(4, "wakakur"));
        let a = baru("izin-guru", &guru);
        let mut x = aksi(&a, "setuju");
        x.tugas = Some(3);
        let b = ubah(&Db, &waka, &a, &x, 9).ok().unwrap().ajuan;
        assert!(boleh_lihat(&orang(3, "guru"), &b));
        assert!(!boleh_lihat(&orang(8, "guru"), &b));
        assert!(!boleh_lihat(&orang(8, "koordinator"), &b));
        x.tugas = Some(1);
        assert!(ubah(&Db, &waka, &a, &x, 9).is_err());
    }
    #[test]
    fn kontak_dirapikan() {
        assert_eq!(nomor_wa("0800-0000-0000").ok().unwrap(), "6280000000000");
        assert_eq!(nomor_wa("+62 800 0000 0000").ok().unwrap(), "6280000000000");
        assert!(nomor_wa("0800?text=x").is_err() && nomor_wa("12").is_err());
        assert!(surel("uji@contoh.example").is_ok() && surel("").is_ok());
        for x in ["a@b", "a b@c.id", "a@b.id?cc=x@y.id", "@b.id", "a@@b.id"] {
            assert!(surel(x).is_err(), "{x}");
        }
    }
}
