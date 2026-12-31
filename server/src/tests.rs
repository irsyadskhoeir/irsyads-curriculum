//! Uji rute HTTP terhadap SQLite sementara. Tidak memerlukan berkas madrasah.
use super::*;
use axum::body::{Body, to_bytes};
use tower::ServiceExt;

struct Folder(PathBuf);
impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
#[derive(Clone)]
struct Browser {
    router: Router,
    cookie: String,
    csrf: String,
}
impl Browser {
    fn baru(router: &Router) -> Self {
        Self {
            router: router.clone(),
            cookie: String::new(),
            csrf: String::new(),
        }
    }
    async fn request(&mut self, path: &str, data: Value, want: u16) -> Value {
        let mut r = Request::builder()
            .uri(format!("/kurikulum/{path}"))
            .header("cookie", &self.cookie);
        let body = if data.is_null() {
            Body::empty()
        } else {
            r = r
                .method("POST")
                .header("content-type", "application/json")
                .header("x-ruang", "kurikulum-v1")
                .header("x-csrf-token", &self.csrf);
            Body::from(data.to_string())
        };
        let response = self
            .router
            .clone()
            .oneshot(r.body(body).unwrap())
            .await
            .unwrap();
        assert_eq!(response.status().as_u16(), want, "{path}");
        if let Some(header) = response.headers().get(header::SET_COOKIE) {
            let h = header.to_str().unwrap();
            assert!(
                h.contains("Path=/kurikulum;")
                    && h.starts_with("ruang_icn=")
                    && h.contains("Secure")
                    && h.contains("HttpOnly")
                    && h.contains("SameSite=Lax")
            );
            self.cookie = h.split(';').next().unwrap().into();
        }
        let bytes = to_bytes(response.into_body(), 1000000).await.unwrap();
        let v: Value = serde_json::from_slice(&bytes).unwrap_or_default();
        if path == "api/session" {
            self.csrf = v["csrf"].as_str().unwrap_or_default().to_owned();
        }
        v
    }
    async fn masuk(&mut self, name: &str, pass: &str) {
        self.request("api/login", json!({"username":name,"password":pass}), 200)
            .await;
        self.request("api/session", Value::Null, 200).await;
        self.request("api/board", Value::Null, 403).await;
        self.request("api/media/sop.json", Value::Null, 403).await;
        self.request(
            "api/password",
            json!({"current":pass,"new_password":format!("{:032x}",rand::random::<u128>())}),
            200,
        )
        .await;
        self.request("api/session", Value::Null, 200).await;
    }
    async fn undang(&mut self, role: &str) -> Browser {
        let info = self
            .request(
                "api/users",
                json!({"username":role,"name":role,"role":role}),
                200,
            )
            .await;
        let mut b = Browser::baru(&self.router);
        b.masuk(role, info["temporary"].as_str().unwrap()).await;
        b
    }
}

#[tokio::test]
async fn akses_dan_revisi() {
    let dir = Folder(env::temp_dir().join(format!("kurikulum-{:032x}", rand::random::<u128>())));
    fs::create_dir(&dir.0).unwrap();
    let path = dir.0.join("uji.sqlite3");
    let mut db = open(&path).unwrap();
    db.execute_batch(include_str!("schema.sql")).unwrap();
    let key = dir.0.join("awal");
    auth::setup(&mut db, key.to_str().unwrap(), false).unwrap();
    let pass = fs::read_to_string(key).unwrap();
    let media = dir.0.join("private/media");
    fs::create_dir_all(&media).unwrap();
    fs::write(media.join("sop.json"), "{}").unwrap();
    let app = router(
        App {
            path: Arc::new(path),
            hashes: Arc::new(Semaphore::new(2)),
            secure: true,
        },
        dir.0.join("rilis"),
        dir.0.join("private"),
    );
    let mut admin = Browser::baru(&app);
    for path in [
        "/api/session",
        "/api/login",
        "/kurikulum/media/sop.json",
        "/kurikulum/private/seed.json",
    ] {
        let response = app
            .clone()
            .oneshot(Request::builder().uri(path).body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::NOT_FOUND, "{path}");
    }
    admin.request("api/media/sop.json", Value::Null, 401).await;
    admin.request("api/board", Value::Null, 401).await;
    admin.masuk("admin", pass.lines().nth(7).unwrap()).await;
    admin.request("api/media/sop.json", Value::Null, 200).await;
    let mut gagal = admin.clone();
    gagal.csrf.clear();
    gagal.request("api/logout", json!({}), 403).await;
    let mut kepala = admin.undang("kepala").await;
    let mut waka = admin.undang("wakakur").await;
    let mut koor = admin.undang("koordinator").await;
    let mut guru = admin.undang("guru").await;
    guru.request(
        "api/users",
        json!({"name":"uji","role":"admin","username":"uji"}),
        403,
    )
    .await;
    let id = guru.request("api/session", Value::Null, 200).await["user"]["id"].clone();
    let rapat = json!({"title":"Agenda uji","status":"Disepakati","date":"2027-01-01","due":"2027-01-03","followup":"Periksa","body":"Ringkasan","proof":"Bukti uji","lead":"Tim","assignee":id});
    let payload = json!({"kind":"raker","data":rapat});
    koor.request("api/entries", payload.clone(), 403).await;
    waka.request("api/entries", payload, 200).await;
    let path = "api/entries/1";
    let save = json!({"action":"save","revision":1,"data":rapat});
    guru.request(path, save.clone(), 403).await;
    waka.request(path, save.clone(), 200).await;
    admin.request(path, save, 409).await;
    waka.request(path, json!({"action":"submit","revision":2}), 200)
        .await;
    let yes = json!({"action":"approve","revision":3,"note":"Catatan pemeriksaan"});
    admin.request(path, yes.clone(), 403).await;
    kepala.request(path, yes, 200).await;
    let report = json!({"action":"report","revision":4,"percent":80,"note":"Laporan"});
    koor.request(path, report.clone(), 403).await;
    let hasil = guru.request(path, report, 200).await;
    assert_eq!(hasil["stage"], "Disetujui");
    assert_eq!(hasil["percent"], 80);
    assert_eq!(hasil["data"]["body"], "Ringkasan");
    let mut program = json!({"kind":"program","data":{"title":"Program uji","status":"Berjalan"}});
    guru.request("api/entries", program.clone(), 403).await;
    let p = koor.request("api/entries", program.clone(), 200).await;
    program["kind"] = json!("evaluasi");
    program["data"]["status"] = json!("Perlu tindak lanjut");
    guru.request("api/entries", program.clone(), 422).await;
    program["data"]["program_id"] = p["id"].clone();
    guru.request("api/entries", program, 200).await;
    guru.request(
        "api/entries",
        json!({"kind":"kebutuhan","data":{"title":"Kebutuhan uji","status":"Diusulkan"}}),
        200,
    )
    .await;
    let data = guru.request("api/board", Value::Null, 200).await;
    assert_eq!(data["entries"].as_array().unwrap().len(), 4);
    assert!(data["users"][0].get("username").is_none());
    admin
        .request(
            &format!("api/users/{id}"),
            json!({"action":"disable","revision":2}),
            200,
        )
        .await;
    guru.request("api/board", Value::Null, 401).await;
}

#[test]
fn skema_worker_bisa_dibuka_ulang() {
    let db = Connection::open_in_memory().unwrap();
    let schema = include_str!("../../edge/schema.sql");
    db.execute_batch(schema).unwrap();
    db.execute("INSERT INTO initialized(id) VALUES(1)", [])
        .unwrap();
    db.execute_batch(schema).unwrap();
    assert_eq!(
        db.query_row("SELECT count(*) FROM initialized", [], |row| row
            .get::<_, i64>(0))
            .unwrap(),
        1
    );
    assert!(
        db.execute(
            "INSERT INTO items(id,kind,code,data) VALUES(1,'evaluasi','EV-01','tidak valid')",
            []
        )
        .is_err()
    );
}
