//! Uji rute HTTP terhadap SQLite sementara. Tidak memerlukan berkas madrasah.
use super::*;
use axum::body::{Body, to_bytes};
use tower::ServiceExt;
#[path = "tests_akademik.rs"]
mod uji_akademik;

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
        if path == "api/akademik" {
            assert_eq!(response.headers()["cache-control"], "private, no-store");
        }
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
        self.request("api/akademik", json!({"aksi":"daftar"}), 403)
            .await;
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

/// Aplikasi dengan basis data sementara dan sandi awal admin.
fn aplikasi() -> (Folder, Router, String) {
    let dir = Folder(env::temp_dir().join(format!("kurikulum-{:032x}", rand::random::<u128>())));
    fs::create_dir(&dir.0).unwrap();
    let path = dir.0.join("uji.sqlite3");
    let mut db = open(&path).unwrap();
    db.execute_batch(include_str!("schema.sql")).unwrap();
    db.execute_batch(akademik::SKEMA).unwrap();
    let key = dir.0.join("awal");
    auth::setup(&mut db, key.to_str().unwrap(), false).unwrap();
    let pass = fs::read_to_string(key).unwrap();
    let media = dir.0.join("private/media");
    fs::create_dir_all(&media).unwrap();
    for nama in ["sop.json", "F-01.pdf", "buku-1.pdf", "buku.pdf"] {
        fs::write(media.join(nama), "{}").unwrap();
    }
    let app = router(
        App {
            path: Arc::new(path),
            hashes: Arc::new(Semaphore::new(2)),
            secure: true,
            drive: Arc::new(HashMap::from([(
                "GDRIVE_BUKU_01".into(),
                "contoh-ID-fiktif_0123456789".into(),
            )])),
        },
        dir.0.join("rilis"),
        dir.0.join("private"),
    );
    (dir, app, pass)
}

#[tokio::test]
async fn akses_dan_revisi() {
    let (_dir, app, pass) = aplikasi();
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

#[tokio::test]
async fn ajuan_dari_kirim_sampai_putus() {
    let (_dir, app, pass) = aplikasi();
    let mut admin = Browser::baru(&app);
    admin.request("api/ajuan", Value::Null, 401).await;
    admin.masuk("admin", pass.lines().nth(7).unwrap()).await;
    let mut guru = admin.undang("guru").await;
    let mut waka = admin.undang("wakakur").await;
    let mut lain = admin.undang("koordinator").await;
    let isi = json!({"alasan":"Keperluan lain","mulai":"2027-01-11","selesai":"2027-01-11","kelas":"X, jam ke-1","bahan":"Latihan mandiri"});
    let baru = json!({"jenis":"izin-guru","isi":isi});
    let a = guru.request("api/ajuan", baru, 200).await;
    assert_eq!(
        (&a["kode"], &a["tahap"]),
        (&json!("AJ-0001"), &json!("Diajukan"))
    );
    let jalur = format!("api/ajuan/{}", a["id"]);
    // Pihak lain tidak melihat ajuan maupun keberadaannya.
    lain.request(&jalur, Value::Null, 404).await;
    let daftar = lain.request("api/ajuan", Value::Null, 200).await;
    assert_eq!(daftar["ajuan"], json!([]));
    assert!(daftar["orang"][0].get("username").is_none());
    let setuju = json!({"aksi":"setuju","revisi":1,"catatan":"","tugas":null});
    guru.request(&jalur, setuju.clone(), 403).await;
    lain.request(&jalur, setuju.clone(), 404).await;
    let b = waka.request(&jalur, setuju.clone(), 200).await;
    assert_eq!(b["tahap"], "Disetujui");
    waka.request(&jalur, setuju, 409).await;
    let r = guru.request(&jalur, Value::Null, 200).await;
    assert_eq!(r["jejak"].as_array().unwrap().len(), 2);
    assert_eq!(r["jejak"][0]["tindakan"], "Menyetujui");
    // Kontak hanya diatur admin, lalu tersedia bagi semua staf.
    let kontak = json!({"wa":"0800 0000 0000","email":"uji@contoh.example"});
    waka.request("api/kontak", kontak.clone(), 403).await;
    admin.request("api/kontak", kontak, 200).await;
    admin.request("api/kontak", json!({"wa":"abc"}), 422).await;
    let d = guru.request("api/ajuan", Value::Null, 200).await;
    assert_eq!(d["kontak"]["wa"], "6280000000000");
}

#[tokio::test]
async fn buku_hanya_lewat_drive_dengan_izin() {
    let (dir, app, pass) = aplikasi();
    fs::create_dir_all(dir.0.join("rilis/kalender")).unwrap();
    fs::write(dir.0.join("rilis/kalender/index.html"), "kalender").unwrap();
    let mut tamu = Browser::baru(&app);
    let buka = |jalur: &str, cookie: &str, metode: &str| {
        let r = Request::builder()
            .uri(format!("/kurikulum/{jalur}"))
            .method(metode)
            .header("cookie", cookie)
            .header("range", "bytes=0-1");
        app.clone().oneshot(r.body(Body::empty()).unwrap())
    };
    tamu.request("api/pustaka", Value::Null, 401).await;
    tamu.request("api/pustaka/1/baca", Value::Null, 401).await;
    let mut admin = Browser::baru(&app);
    admin.masuk("admin", pass.lines().nth(7).unwrap()).await;
    let mut guru = admin.undang("guru").await;
    let mut koor = admin.undang("koordinator").await;
    // Tanpa matriks, semua buku tertutup bagi semua orang.
    admin.request("api/pustaka/1/baca", Value::Null, 403).await;
    guru.request("api/pustaka/1/baca", Value::Null, 403).await;
    let izin = json!({"peran":["guru"],"akun":[]});
    let baru = json!({"revisi":0,"buku":{"1":izin,"3":izin}});
    guru.request("api/pustaka", baru.clone(), 403).await;
    admin
        .request("api/pustaka", json!({"revisi":0,"buku":{"2":izin}}), 422)
        .await;
    admin.request("api/pustaka", baru.clone(), 200).await;
    admin.request("api/pustaka", baru, 409).await;
    // Izin berlaku per buku, dan konfigurasi kosong tidak memakai berkas lama.
    let r = buka("api/pustaka/1/baca", &guru.cookie, "GET")
        .await
        .unwrap();
    assert_eq!(r.status(), StatusCode::FOUND);
    assert_eq!(
        r.headers()["location"],
        "https://drive.google.com/file/d/contoh-ID-fiktif_0123456789/view"
    );
    assert_eq!(r.headers()["cache-control"], "private, no-store");
    assert_eq!(r.headers()["referrer-policy"], "no-referrer");
    guru.request("api/pustaka/3/baca", Value::Null, 404).await;
    guru.request("api/pustaka/2/baca", Value::Null, 403).await;
    guru.request("api/pustaka/9/baca", Value::Null, 404).await;
    koor.request("api/pustaka/1/baca", Value::Null, 403).await;
    let k = guru.request("api/pustaka", Value::Null, 200).await;
    assert_eq!(k["buku"]["1"], json!({"boleh":true,"siap":true}));
    assert_eq!(k["buku"]["3"], json!({"boleh":true,"siap":false}));
    assert!(k.get("akses").is_none() && !k.to_string().contains("fiktif"));
    let k = admin.request("api/pustaka", Value::Null, 200).await;
    assert_eq!(k["tautan"]["1"], true);
    assert!(!k.to_string().contains("fiktif"));
    // Berkas buku lama ditolak untuk setiap metode; formulir tetap tersedia bagi staf.
    for metode in ["GET", "HEAD", "POST", "PUT", "OPTIONS"] {
        for nama in ["buku-1.pdf", "buku.pdf", "buku%2D1.pdf", "cetak.pdf"] {
            for cookie in [&admin.cookie, ""] {
                let r = buka(&format!("api/media/{nama}"), cookie, metode)
                    .await
                    .unwrap();
                assert!(
                    matches!(r.status().as_u16(), 403 | 404),
                    "{metode} {nama} {}",
                    r.status()
                );
            }
        }
    }
    guru.request("api/media/F-01.pdf", Value::Null, 200).await;
    guru.request("api/media/sop.json", Value::Null, 200).await;
    // Kalender publik, tempat unduhan dibuat di peramban, tidak memerlukan sesi.
    let r = buka("kalender/", "", "GET").await.unwrap();
    assert!(r.status().is_success());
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

#[tokio::test]
async fn perubahan_tugas_mencabut_izin_pribadi_dan_menjaga_riwayat() {
    let (_dir, app, pass) = aplikasi();
    let mut admin = Browser::baru(&app);
    admin.masuk("admin", pass.lines().nth(7).unwrap()).await;
    let mut guru = admin.undang("guru").await;
    let pengguna = guru.request("api/session", Value::Null, 200).await;
    let id = pengguna["user"]["id"].as_i64().unwrap();
    let akun = format!("api/users/{id}");
    for (i, perintah) in ["edit", "disable"].into_iter().enumerate() {
        let revisi = i * 2;
        let lama = json!({"revisi":revisi,"buku":{"2":{"peran":["kepala"],"akun":[id]},"gabungan":{"peran":[],"akun":[id]}}});
        admin.request("api/pustaka", lama.clone(), 200).await;
        admin
            .request(
                &akun,
                json!({"action":perintah,"revision":2+i,"role":"koordinator"}),
                200,
            )
            .await;
        let baru = admin.request("api/pustaka", Value::Null, 200).await;
        assert_eq!(baru["akses"]["revisi"], revisi + 2);
        assert_eq!(
            baru["akses"]["buku"],
            json!({"2":{"peran":["kepala"],"akun":[]}})
        );
        let mut stale = lama;
        stale["revisi"] = json!(revisi + 1);
        admin.request("api/pustaka", stale, 409).await;
        guru.request("api/pustaka", Value::Null, 401).await;
    }
    admin
        .request(&akun, json!({"action":"enable","revision":4}), 200)
        .await;
    let akhir = admin.request("api/pustaka", Value::Null, 200).await;
    assert_eq!(akhir["akses"]["buku"]["2"]["akun"], json!([]));
    assert_eq!(akhir["akses"]["revisi"], 4);
}
