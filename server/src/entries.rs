use super::*;

#[derive(Serialize, Deserialize, Default, Clone, Debug)]
#[serde(default, deny_unknown_fields)]
pub struct Fields {
    title: String,
    body: String,
    status: String,
    lead: String,
    assignee: Option<i64>,
    date: String,
    due: String,
    progress: Option<u8>,
    proof: String,
    followup: String,
    program_id: Option<i64>,
    checks: Vec<bool>,
    amount: Option<i64>,
}
#[derive(Serialize)]
struct Entry {
    id: i64,
    kind: String,
    code: String,
    data: Fields,
    source: Option<Value>,
    stage: String,
    creator: Option<i64>,
    updated_by: Option<i64>,
    updated: i64,
    percent: Option<u8>,
    report: Option<String>,
    revision: i64,
}
fn statuses(kind: &str) -> &'static [&'static str] {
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
fn allowed_create(u: &User, k: &str) -> bool {
    u.manager()
        || (u.role == "koordinator" && k != "raker")
        || (u.role == "guru" && matches!(k, "evaluasi" | "kebutuhan"))
}
fn editable(u: &User, e: &Entry) -> bool {
    matches!(e.stage.as_str(), "Draf" | "Perlu revisi")
        && allowed_create(u, &e.kind)
        && (u.manager() || e.creator == Some(u.id) || e.data.assignee == Some(u.id))
}
pub fn seed(db: &Connection, text: &str) -> Result<()> {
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
            db.execute(
                "INSERT INTO entries(kind,code,data,source) VALUES(?,?,?,?)",
                params![
                    kind,
                    code,
                    serde_json::to_string(&data)?,
                    source.to_string()
                ],
            )?;
        }
    }
    Ok(())
}
const SELECT: &str = "SELECT id,kind,code,data,source,stage,creator,updated_by,updated,revision,percent,report FROM entries LEFT JOIN followups ON entry=entries.id";
fn read(r: &rusqlite::Row<'_>) -> rusqlite::Result<Entry> {
    fn decode<T: serde::de::DeserializeOwned>(s: String) -> rusqlite::Result<T> {
        serde_json::from_str(&s).map_err(|err| {
            rusqlite::Error::FromSqlConversionFailure(3, rusqlite::types::Type::Text, Box::new(err))
        })
    }
    Ok(Entry {
        id: r.get(0)?,
        kind: r.get(1)?,
        code: r.get(2)?,
        data: decode(r.get(3)?)?,
        source: r.get::<_, Option<String>>(4)?.map(decode).transpose()?,
        stage: r.get(5)?,
        creator: r.get(6)?,
        updated_by: r.get(7)?,
        updated: r.get(8)?,
        revision: r.get(9)?,
        percent: r.get(10)?,
        report: r.get(11)?,
    })
}
fn get_entry(db: &Connection, id: i64) -> Result<Entry> {
    db.query_row(&format!("{SELECT} WHERE id=?"), [id], read)
        .optional()?
        .ok_or(ABSENT)
}
fn can_report(u: &User, e: &Entry) -> bool {
    e.stage == "Disetujui"
        && !u.head()
        && (u.manager()
            || e.data.assignee == Some(u.id)
            || (e.creator == Some(u.id) && allowed_create(u, &e.kind)))
}
fn row_with_permissions(e: &Entry, u: &User) -> Value {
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
fn validate(
    db: &Connection,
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
        && !db.query_row(
            "SELECT EXISTS(SELECT 1 FROM entries WHERE id=? AND kind='program')",
            [id],
            |r| r.get::<_, bool>(0),
        )?
    {
        return Err(bad("Program tidak ditemukan."));
    }
    if d.assignee != old.and_then(|e| e.data.assignee) {
        if !u.manager() {
            return Err(FORBID);
        }
        if let Some(id) = d.assignee {
            let role: String = db
                .query_row(
                    "SELECT role FROM users WHERE id=? AND active=1",
                    [id],
                    |r| r.get(0),
                )
                .optional()?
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
fn events(db: &Connection, entry: Option<i64>, admin: bool) -> Result<Vec<Value>> {
    let select = if entry.is_some() {
        "ev.entry=?"
    } else if admin {
        "? IS NULL"
    } else {
        "ev.entry IS NOT NULL AND ? IS NULL"
    };
    let limit = if entry.is_some() { 200 } else { 24 };
    let sql = format!(
        "SELECT ev.id,ev.entry,u.name,ev.actor_role,ev.action,ev.note,ev.version,ev.stamp,e.code,e.kind,e.data->>'title',ev.snapshot FROM events ev JOIN users u ON ev.actor=u.id LEFT JOIN entries e ON e.id=ev.entry WHERE {select} ORDER BY ev.id DESC LIMIT {limit}"
    );
    let mut stmt = db.prepare(&sql)?;
    let records = stmt
        .query_map([entry], |r| {
            Ok(json!({
            "id":r.get::<_,i64>(0)?,"entry":r.get::<_,Option<i64>>(1)?,"name":r.get::<_,String>(2)?,"role":r.get::<_,String>(3)?,
            "action":r.get::<_,String>(4)?,"note":r.get::<_,String>(5)?,"revision":r.get::<_,i64>(6)?,"stamp":r.get::<_,i64>(7)?,
            "code":r.get::<_,Option<String>>(8)?,"kind":r.get::<_,Option<String>>(9)?,"title":r.get::<_,Option<String>>(10)?,
            "previous":if entry.is_some(){r.get::<_,Option<String>>(11)?.and_then(|s|serde_json::from_str::<Value>(&s).ok())}else{None}
            }))
        })?
        .collect::<rusqlite::Result<_>>()?;
    Ok(records)
}
#[derive(Deserialize)]
pub struct Version {
    since: Option<i64>,
}
pub async fn board(
    State(app): State<App>,
    Extension(s): Extension<Session>,
    axum::extract::Query(v): axum::extract::Query<Version>,
) -> Result<Json<Value>> {
    app.db(move |db| -> Result<Json<Value>> {
        let tx = db.transaction()?;
        let u = auth::find(&tx, &s.key)?.ok_or(UNAUTH)?.user;
        let revision: i64 = tx.query_row("SELECT coalesce(max(id),0) FROM events", [], |r| r.get(0))?;
        if v.since == Some(revision) {
            return Ok(Json(json!({"revision":revision,"unchanged":true,"user":u.id})));
        }
        let mut stmt = tx.prepare(&format!("{SELECT} ORDER BY id"))?;
        let list = stmt.query_map([], read)?.map(|r| r.map(|e| row_with_permissions(&e, &u))).collect::<rusqlite::Result<Vec<_>>>()?;
        let types = ["program", "evaluasi", "kebutuhan", "raker"];
        let status = types.iter().map(|k| (k.to_string(), json!(statuses(k)))).collect::<serde_json::Map<_, _>>();
        let create: Vec<_> = types.into_iter().filter(|k| allowed_create(&u, k)).collect();
        Ok(Json(json!({"user":u.id,"users":auth::directory(&tx,u.admin())?,"entries":list,"revision":revision,"events":events(&tx,None,u.admin())?,"create":create,"statuses":status})))
    })
    .await
}
pub async fn history(State(app): State<App>, Path(id): Path<i64>) -> Result<Json<Value>> {
    app.db(move |db| {
        get_entry(db, id)?;
        Ok(Json(json!(events(db, Some(id), false)?)))
    })
    .await
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct New {
    kind: String,
    data: Fields,
}
pub async fn create(
    State(app): State<App>,
    Extension(s): Extension<Session>,
    Json(mut n): Json<New>,
) -> Result<Json<Value>> {
    app.write(s, move |db, u| {
        let k = n.kind.as_str();
        if !allowed_create(u, k) {
            return Err(FORBID);
        }
        let prefix = match k {
            "program" => "PR",
            "evaluasi" => "EV",
            "kebutuhan" => "KB",
            "raker" => "RK",
            _ => return Err(bad("Jenis data salah.")),
        };
        validate(db, u, k, &mut n.data, None)?;
        let no: i64 = db.query_row("SELECT count(*)+1 FROM entries WHERE kind=?", [k], |r| {
            r.get(0)
        })?;
        let code = format!("{prefix}-{no:02}");
        db.execute(
            "INSERT INTO entries(kind,code,data,creator,updated_by) VALUES (?,?,?,?,?)",
            params![k, code, serde_json::to_string(&n.data)?, u.id, u.id],
        )?;
        let id = db.last_insert_rowid();
        record(db, u, Some(id), "Membuat draf", "", 1, None)?;
        Ok(Json(row_with_permissions(&get_entry(db, id)?, u)))
    })
    .await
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
pub async fn modify(
    State(app): State<App>,
    Extension(s): Extension<Session>,
    Path(id): Path<i64>,
    Json(b): Json<Modify>,
) -> Result<Json<Value>> {
    app.write(s, move |db, u| -> Result<Json<Value>> {
        let e = get_entry(db, id)?;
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
            record(db, u, Some(id), "Komentar", &note, e.revision, None)?;
            return Ok(Json(row_with_permissions(&e, u)));
        }
        if b.action != "save" && b.data.is_some() {
            return Err(bad("Simpan perubahan sebelum mengubah tahap."));
        }
        let mut data = e.data.clone();
        let (stage, label) = match b.action.as_str() {
            "save" if editable(u, &e) => {
                data = b.data.ok_or(bad("Isian belum tersedia."))?;
                validate(db, u, &e.kind, &mut data, Some(&e))?;
                ("Draf", "Menyunting")
            }
            "submit" if editable(u, &e) => {
                ready(&data, &e.kind)?;
                ("Diajukan", "Mengajukan")
            }
            "approve" if u.head() && e.stage == "Diajukan" && e.updated_by != Some(u.id) => ("Disetujui", "Menyetujui"),
            "return" if u.head() && e.stage == "Diajukan" => ("Perlu revisi", "Meminta revisi"),
            "reopen" if u.head() && e.stage == "Disetujui" => {
                db.execute("DELETE FROM followups WHERE entry=?", [id])?;
                ("Perlu revisi", "Membuka kembali")
            }
            "report" if can_report(u, &e) => {
                let percent = b.percent.filter(|v| *v <= 100).ok_or(bad("Isi kemajuan antara 0 dan 100 persen."))?;
                if note.is_empty() {
                    return Err(bad("Lengkapi laporan dengan hasil atau bukti pekerjaan."));
                }
                db.execute("INSERT INTO followups(entry,percent,report) VALUES(?,?,?) ON CONFLICT(entry) DO UPDATE SET percent=excluded.percent,report=excluded.report", params![id, percent, note])?;
                note = format!("{percent}% · {note}");
                ("Disetujui", "Melaporkan tindak lanjut")
            }
            _ => return Err(FORBID),
        };
        if matches!(b.action.as_str(), "return" | "reopen" | "approve") && note.is_empty() {
            return Err(bad("Tambahkan catatan pemeriksaan atau nomor bukti."));
        }
        let snapshot = json!({"stage":e.stage,"data":e.data,"percent":e.percent,"report":e.report}).to_string();
        if db.execute("UPDATE entries SET stage=?,data=?,updated_by=?,updated=unixepoch(),revision=revision+1 WHERE id=? AND revision=?", params![stage, serde_json::to_string(&data)?, u.id, id, e.revision])? != 1 {
            return Err(CONFLICT);
        }
        record(db, u, Some(id), label, &note, e.revision + 1, Some(&snapshot))?;
        Ok(Json(row_with_permissions(&get_entry(db, id)?, u)))
    })
    .await
}
