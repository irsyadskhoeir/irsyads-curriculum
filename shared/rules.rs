//! Aturan bersama untuk basis data lokal dan Durable Object.
use super::*;
pub trait Lookup {
    fn program_exists(&self, id: i64) -> Result<bool>;
    fn active_role(&self, id: i64) -> Result<Option<String>>;
}
#[derive(Serialize, Deserialize, Default, Clone, Debug)]
#[serde(default, deny_unknown_fields)]
pub struct Fields {
    pub title: String,
    pub body: String,
    pub status: String,
    pub lead: String,
    pub assignee: Option<i64>,
    pub date: String,
    pub due: String,
    pub progress: Option<u8>,
    pub proof: String,
    pub followup: String,
    pub program_id: Option<i64>,
    pub checks: Vec<bool>,
    pub amount: Option<i64>,
}
#[derive(Serialize, Deserialize)]
pub struct Entry {
    pub id: i64,
    pub kind: String,
    pub code: String,
    pub data: Fields,
    pub source: Option<Value>,
    pub stage: String,
    pub creator: Option<i64>,
    pub updated_by: Option<i64>,
    pub updated: i64,
    pub percent: Option<u8>,
    pub report: Option<String>,
    pub revision: i64,
}
pub fn statuses(kind: &str) -> &'static [&'static str] {
    match kind {
        "program" => &[
            "Direncanakan",
            "Berjalan",
            "Terlaksana sebagian",
            "Terlaksana",
            "Perlu verifikasi",
            "Belum berjalan",
            "Ditunda",
            "Dibatalkan",
        ],
        "evaluasi" => &["Perlu tindak lanjut", "Dalam tindak lanjut", "Tuntas"],
        "kebutuhan" => &[
            "Diusulkan",
            "Dalam proses",
            "Tersedia sebagian",
            "Terpenuhi",
            "Ditunda",
            "Dibatalkan",
        ],
        "raker" => &[
            "Belum dibahas",
            "Dibahas",
            "Ditunda",
            "Disepakati",
            "Ditolak",
        ],
        _ => &[],
    }
}
pub fn allowed_create(u: &User, k: &str) -> bool {
    u.manager()
        || (u.role == "koordinator" && k != "raker")
        || (u.role == "guru" && matches!(k, "evaluasi" | "kebutuhan"))
}
fn editable(u: &User, e: &Entry) -> bool {
    matches!(e.stage.as_str(), "Draf" | "Perlu revisi")
        && allowed_create(u, &e.kind)
        && (u.manager() || e.creator == Some(u.id) || e.data.assignee == Some(u.id))
}
pub fn seeds(
    text: &str,
    mut insert: impl FnMut(&str, String, Fields, &Value) -> Result<()>,
) -> Result<()> {
    let init: Value = serde_json::from_str(text)?;
    for (key, kind) in [
        ("program", "program"),
        ("agenda", "raker"),
        ("need", "kebutuhan"),
    ] {
        for (i, source) in init[key]
            .as_array()
            .ok_or(bad("Format data awal salah."))?
            .iter()
            .enumerate()
        {
            let s = |field: &str| source[field].as_str().unwrap_or_default().to_string();
            let (code, data) = match kind {
                "program" => (
                    s("code"),
                    Fields {
                        title: s("name"),
                        lead: s("lead"),
                        status: s("status"),
                        followup: s("action"),
                        ..Default::default()
                    },
                ),
                "raker" => (
                    format!("RK-{}", s("id")),
                    Fields {
                        title: s("title"),
                        status: "Belum dibahas".into(),
                        ..Default::default()
                    },
                ),
                _ => (
                    format!("KB-{:02}", i + 1),
                    Fields {
                        title: source[0]
                            .as_str()
                            .ok_or(bad("Nama kebutuhan atau pelaksana kosong."))?
                            .into(),
                        lead: source[1]
                            .as_str()
                            .ok_or(bad("Nama kebutuhan atau pelaksana kosong."))?
                            .into(),
                        body: source[3]
                            .as_str()
                            .ok_or(bad("Nama kebutuhan atau pelaksana kosong."))?
                            .into(),
                        status: "Diusulkan".into(),
                        checks: vec![
                            false;
                            source[4]
                                .as_array()
                                .ok_or(bad("Daftar pemeriksaan tidak valid."))?
                                .len()
                        ],
                        ..Default::default()
                    },
                ),
            };
            insert(kind, code, data, source)?;
        }
    }
    Ok(())
}
fn can_report(u: &User, e: &Entry) -> bool {
    e.stage == "Disetujui"
        && !u.head()
        && (u.manager()
            || e.data.assignee == Some(u.id)
            || (e.creator == Some(u.id) && allowed_create(u, &e.kind)))
}
pub fn row_with_permissions(e: &Entry, u: &User) -> Value {
    let mut out = json!(e);
    out["can_report"] = json!(can_report(u, e));
    out["editable"] = json!(editable(u, e));
    out["reviewable"] = json!(u.head() && e.stage == "Diajukan" && e.updated_by != Some(u.id));
    out
}
fn norm(t: &mut String, n: usize) -> Result<()> {
    *t = t.trim().into();
    if t.chars().count() > n || t.contains('\0') {
        return Err(bad(
            "Isian terlalu panjang atau memuat karakter yang tidak didukung.",
        ));
    }
    Ok(())
}
pub fn validate(
    db: &impl Lookup,
    u: &User,
    kind: &str,
    d: &mut Fields,
    old: Option<&Entry>,
) -> Result<()> {
    norm(&mut d.title, 160)?;
    norm(&mut d.body, 4500)?;
    norm(&mut d.status, 100)?;
    norm(&mut d.lead, 130)?;
    norm(&mut d.proof, 1500)?;
    norm(&mut d.followup, 2500)?;
    if d.title.chars().count() < 3 {
        return Err(bad("Judul minimal tiga karakter."));
    }
    if !statuses(kind).contains(&d.status.as_str())
        && !old.is_some_and(|e| e.data.status == d.status)
    {
        return Err(bad("Status tidak sesuai jenis data."));
    }
    if d.progress.is_some_and(|p| p > 100)
        || d.amount
            .is_some_and(|v| !(0..=1_000_000_000_000).contains(&v) || kind != "kebutuhan")
    {
        return Err(bad("Periksa persentase atau nominal biaya."));
    }
    if d.checks.len() != old.map_or(0, |e| e.data.checks.len()) {
        return Err(bad("Jumlah butir pemeriksaan berubah."));
    }
    let format = time::macros::format_description!("[year]-[month]-[day]");
    for date in [&d.date, &d.due] {
        if !date.is_empty() && time::Date::parse(date, format).is_err() {
            return Err(bad("Tanggal tidak valid."));
        }
    }
    if !d.due.is_empty() && d.due < d.date {
        return Err(bad("Tenggat tidak boleh sebelum tanggal kegiatan."));
    }
    if kind == "program" && d.program_id.is_some() {
        return Err(bad("Program induk tidak boleh ditautkan ke program lain."));
    }
    if kind == "evaluasi" && d.program_id.is_none() {
        return Err(bad("Pilih program yang dievaluasi."));
    }
    if let Some(id) = d.program_id
        && !db.program_exists(id)?
    {
        return Err(bad("Program tidak ditemukan."));
    }
    if d.assignee != old.and_then(|e| e.data.assignee) {
        if !u.manager() {
            return Err(FORBID);
        }
        if let Some(id) = d.assignee {
            let role = db
                .active_role(id)?
                .ok_or(bad("Periksa akun yang ditugaskan."))?;
            if role == "kepala" || (role == "guru" && kind == "program") {
                return Err(bad("Peran akun tidak dapat menyunting jenis data ini."));
            }
        }
    }
    Ok(())
}
fn ready(d: &Fields, kind: &str) -> Result<()> {
    if d.body.is_empty() || d.lead.is_empty() || d.proof.is_empty() {
        return Err(bad(
            "Lengkapi uraian, penanggung jawab dan rujukan bukti sebelum mengajukan.",
        ));
    }
    if d.status == "Belum dibahas"
        || kind == "raker" && (d.date.is_empty() || d.due.is_empty() || d.followup.is_empty())
    {
        return Err(bad(
            "Isi hasil rapat, tanggal, tenggat dan tindak lanjut lebih dahulu.",
        ));
    }
    if kind == "evaluasi" && (d.date.is_empty() || d.followup.is_empty()) {
        return Err(bad("Lengkapi tanggal dan tindak lanjut evaluasi."));
    }
    Ok(())
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct New {
    pub kind: String,
    pub data: Fields,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Modify {
    action: String,
    revision: i64,
    note: Option<String>,
    data: Option<Fields>,
    percent: Option<u8>,
}

pub struct Change {
    pub stage: &'static str,
    pub label: &'static str,
    pub note: String,
    pub data: Fields,
    pub followup: Option<(u8, String)>,
}
pub fn change(db: &impl Lookup, u: &User, e: &Entry, b: Modify) -> Result<Change> {
    let mut followup = None;
    if b.revision != e.revision {
        return Err(CONFLICT);
    }
    let mut note = b.note.unwrap_or_default();
    norm(&mut note, 1500)?;
    if b.action != "report" && b.percent.is_some() {
        return Err(bad("Pilih tindakan laporan kemajuan."));
    }
    if b.action == "comment" {
        if note.is_empty() {
            return Err(bad("Masukkan komentar."));
        }
        return Ok(Change {
            stage: "",
            label: "Komentar",
            note,
            data: e.data.clone(),
            followup: None,
        });
    }
    if b.action != "save" && b.data.is_some() {
        return Err(bad("Simpan perubahan sebelum mengubah tahap."));
    }
    let mut data = e.data.clone();
    let (stage, label) = match b.action.as_str() {
        "save" if editable(u, e) => {
            data = b.data.ok_or(bad("Isian belum tersedia."))?;
            validate(db, u, &e.kind, &mut data, Some(e))?;
            ("Draf", "Menyunting")
        }
        "submit" if editable(u, e) => {
            ready(&data, &e.kind)?;
            ("Diajukan", "Mengajukan")
        }
        "approve" if u.head() && e.stage == "Diajukan" && e.updated_by != Some(u.id) => {
            ("Disetujui", "Menyetujui")
        }
        "return" if u.head() && e.stage == "Diajukan" => ("Perlu revisi", "Meminta revisi"),
        "reopen" if u.head() && e.stage == "Disetujui" => ("Perlu revisi", "Membuka kembali"),
        "report" if can_report(u, e) => {
            let percent = b
                .percent
                .filter(|v| *v <= 100)
                .ok_or(bad("Isi kemajuan antara 0 dan 100 persen."))?;
            if note.is_empty() {
                return Err(bad("Lengkapi laporan dengan hasil atau bukti pekerjaan."));
            }
            followup = Some((percent, note.clone()));
            note = format!("{percent}% · {note}");
            ("Disetujui", "Melaporkan tindak lanjut")
        }
        _ => return Err(FORBID),
    };
    if matches!(b.action.as_str(), "return" | "reopen" | "approve") && note.is_empty() {
        return Err(bad("Tambahkan catatan pemeriksaan atau nomor bukti."));
    }

    Ok(Change {
        stage,
        label,
        note,
        data,
        followup,
    })
}
