use super::*;
use crate::rules::*;
impl Lookup for Connection {
    fn program_exists(&self, id: i64) -> Result<bool> {
        Ok(self.query_row(
            "SELECT EXISTS(SELECT 1 FROM entries WHERE id=? AND kind='program')",
            [id],
            |r| r.get(0),
        )?)
    }
    fn active_role(&self, id: i64) -> Result<Option<String>> {
        Ok(self
            .query_row(
                "SELECT role FROM users WHERE id=? AND active=1",
                [id],
                |r| r.get(0),
            )
            .optional()?)
    }
}
pub fn seed(db: &Connection, text: &str) -> Result<()> {
    seeds(text, |kind, code, data, source| {
        db.execute(
            "INSERT INTO entries(kind,code,data,source) VALUES(?,?,?,?)",
            params![
                kind,
                code,
                serde_json::to_string(&data)?,
                source.to_string()
            ],
        )?;
        Ok(())
    })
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
pub async fn modify(
    State(app): State<App>,
    Extension(s): Extension<Session>,
    Path(id): Path<i64>,
    Json(b): Json<Modify>,
) -> Result<Json<Value>> {
    app.write(s, move |db, u| -> Result<Json<Value>> {
        let e = get_entry(db, id)?;
        let Change{stage,label,note,data,followup}=change(db,u,&e,b)?;
        if label=="Komentar" {
            record(db,u,Some(id),label,&note,e.revision,None)?;
            return Ok(Json(row_with_permissions(&e,u)));
        }
        if stage=="Perlu revisi" && e.stage=="Disetujui"{
            db.execute("DELETE FROM followups WHERE entry=?",[id])?;
        }
        if let Some((percent,detail))=followup{
            db.execute("INSERT INTO followups(entry,percent,report) VALUES(?,?,?) ON CONFLICT(entry) DO UPDATE SET percent=excluded.percent,report=excluded.report",params![id,percent,detail])?;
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
