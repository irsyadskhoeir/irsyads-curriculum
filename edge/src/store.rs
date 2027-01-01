//! Satu basis data SQLite untuk seluruh tim, dengan riwayat setiap perubahan.
use super::*;
use rules::{Entry, Lookup, New};
use worker::{SqlStorage, SqlStorageValue};

pub struct Board(pub SqlStorage);
#[derive(Deserialize)]
struct Row {
    data: String,
}
#[derive(Deserialize)]
struct Number {
    n: i64,
}
impl Lookup for Board {
    fn program_exists(&self, id: i64) -> Result<bool> {
        Ok(self.number(
            "SELECT count(*) AS n FROM items WHERE id=? AND kind='program'",
            vec![id.into()],
        )? > 0)
    }
    fn active_role(&self, id: i64) -> Result<Option<String>> {
        Ok(self
            .0
            .exec(
                "SELECT json_extract(data,'$.role') AS data FROM people WHERE id=? AND json_extract(data,'$.active')=1",
                vec![id.into()],
            )?
            .to_array::<Row>()?
            .pop()
            .map(|r| r.data))
    }
}
impl Board {
    pub fn number(&self, query: &str, values: Vec<SqlStorageValue>) -> Result<i64> {
        Ok(self.0.exec(query, values)?.one::<Number>()?.n)
    }
    pub fn rows<T: serde::de::DeserializeOwned>(
        &self,
        sql: &str,
        args: Vec<SqlStorageValue>,
    ) -> Result<Vec<T>> {
        self.0
            .exec(sql, args)?
            .to_array::<Row>()?
            .into_iter()
            .map(|r| Ok(serde_json::from_str(&r.data)?))
            .collect()
    }
    pub fn init(&self) -> Result<()> {
        for sql in include_str!("../schema.sql")
            .split(';')
            .chain(akademik::SKEMA.split(';'))
            .filter(|q| !q.trim().is_empty())
        {
            self.0.exec(sql, None)?;
        }
        Ok(())
    }
    pub fn needs_seed(&self) -> Result<bool> {
        Ok(self.number("SELECT count(*) AS n FROM initialized", vec![])? == 0)
    }
    pub fn seed(&self, text: &str) -> Result<()> {
        if !self.needs_seed()? {
            return Ok(());
        }
        if self.number("SELECT count(*) AS n FROM items", vec![])? == 0 {
            rules::seeds(text, |kind, code, data, source| {
                self.insert(kind, code, data, Some(source.clone()), None)?;
                Ok(())
            })?;
        }
        self.0.exec("INSERT INTO initialized(id) VALUES(1)", None)?;
        Ok(())
    }
    fn insert(
        &self,
        kind: &str,
        code: String,
        data: rules::Fields,
        source: Option<Value>,
        creator: Option<i64>,
    ) -> Result<Entry> {
        let id = self.number("SELECT coalesce(max(id),0)+1 AS n FROM items", vec![])?;
        let e = Entry {
            id,
            code,
            kind: kind.into(),
            data,
            source,
            stage: "Draf".into(),
            creator,
            updated_by: creator,
            updated: self.number("SELECT unixepoch() AS n", vec![])?,
            percent: None,
            report: None,
            revision: 1,
        };
        self.0.exec(
            "INSERT INTO items(id,kind,code,data) VALUES (?,?,?,?)",
            vec![
                id.into(),
                kind.into(),
                e.code.clone().into(),
                serde_json::to_string(&e)?.into(),
            ],
        )?;
        Ok(e)
    }
    pub fn board(&self, u: &User, since: Option<i64>) -> Result<Value> {
        let revision = self.number("SELECT coalesce(max(id),0) AS n FROM events", vec![])?;
        if since == Some(revision) {
            return Ok(json!({"unchanged":true,"revision":revision,"user":u.id}));
        }
        let list = self
            .rows::<Entry>("SELECT data FROM items ORDER BY id", vec![])?
            .into_iter()
            .map(|e| rules::row_with_permissions(&e, u))
            .collect::<Vec<_>>();
        let people=self.rows::<Value>(if u.admin(){"SELECT data FROM people ORDER BY username"}else{"SELECT json_remove(data,'$.username','$.must_change','$.revision') AS data FROM people ORDER BY username"},vec![])?;
        let events=self.rows::<Value>(if u.admin(){"SELECT json_remove(data,'$.previous') AS data FROM events ORDER BY id DESC LIMIT 24"}else{"SELECT json_remove(data,'$.previous') AS data FROM events WHERE entry IS NOT NULL ORDER BY id DESC LIMIT 24"},vec![])?;
        let kinds = ["program", "evaluasi", "kebutuhan", "raker"];
        let statuses = kinds
            .iter()
            .map(|k| ((*k).to_string(), json!(rules::statuses(k))))
            .collect::<serde_json::Map<_, _>>();
        let create = kinds
            .into_iter()
            .filter(|k| rules::allowed_create(u, k))
            .collect::<Vec<_>>();
        Ok(
            json!({"entries":list,"users":people,"user":u.id,"revision":revision,"events":events,"create":create,"statuses":statuses}),
        )
    }
    fn get(&self, id: i64) -> Result<Entry> {
        self.rows("SELECT data FROM items WHERE id=?", vec![id.into()])?
            .pop()
            .ok_or(ABSENT)
    }
    pub fn history(&self, id: i64) -> Result<Value> {
        self.get(id)?;
        Ok(json!(self.rows::<Value>(
            "SELECT data FROM events WHERE entry=? ORDER BY id DESC LIMIT 200",
            vec![id.into()]
        )?))
    }
    fn record(
        &self,
        u: &User,
        e: &Entry,
        label: &str,
        note: &str,
        previous: Value,
    ) -> Result<Value> {
        let id = self.number("SELECT coalesce(max(id),0)+1 AS n FROM events", vec![])?;
        let stamp = self.number("SELECT unixepoch() AS n", vec![])?;
        let ev = json!({"id":id,"entry":e.id,"role":u.role,"name":u.name,"code":e.code,"kind":e.kind,"title":e.data.title,"action":label,"note":note,"revision":e.revision,"stamp":stamp,"previous":previous});
        self.0.exec(
            "INSERT INTO events(id,entry,data) VALUES(?,?,?)",
            vec![id.into(), e.id.into(), ev.to_string().into()],
        )?;
        Ok(rules::row_with_permissions(e, u))
    }
    pub fn create(&self, u: &User, body: Value) -> Result<Value> {
        let mut n: New = serde_json::from_value(body)?;
        let k = n.kind.as_str();
        let prefix = match k {
            "program" => "PR",
            "kebutuhan" => "KB",
            "evaluasi" => "EV",
            "raker" => "RK",
            _ => return Err(bad("Jenis data salah.")),
        };
        if !rules::allowed_create(u, k) {
            return Err(FORBID);
        }
        rules::validate(self, u, k, &mut n.data, None)?;
        let no = self.number(
            "SELECT count(*)+1 AS n FROM items WHERE kind=?",
            vec![k.into()],
        )?;
        let e = self.insert(k, format!("{prefix}-{no:02}"), n.data, None, Some(u.id))?;
        self.record(u, &e, "Membuat draf", "", Value::Null)
    }
    pub fn modify(&self, u: &User, id: i64, body: Value) -> Result<Value> {
        let mut e = self.get(id)?;
        let c = rules::change(self, u, &e, serde_json::from_value(body)?)?;
        if c.label == "Komentar" {
            return self.record(u, &e, c.label, &c.note, Value::Null);
        }
        let snapshot = json!({"data":e.data,"stage":e.stage,"percent":e.percent,"report":e.report});
        if c.stage == "Perlu revisi" && e.stage == "Disetujui" {
            e.percent = None;
            e.report = None;
        }
        if let Some((percent, detail)) = c.followup {
            e.percent = Some(percent);
            e.report = Some(detail)
        }
        e.revision += 1;
        e.stage = c.stage.into();
        e.data = c.data;
        e.updated_by = Some(u.id);
        e.updated = self.number("SELECT unixepoch() AS n", vec![])?;
        self.0.exec(
            "UPDATE items SET data=? WHERE id=?",
            vec![serde_json::to_string(&e)?.into(), id.into()],
        )?;
        self.record(u, &e, c.label, &c.note, snapshot)
    }
}
