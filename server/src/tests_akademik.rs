use super::*;
const API: &str = "api/akademik";
fn buka(b: &str) -> Value {
    json!({"aksi":"buka","kelas":1,"bagian":b})
}
async fn ubah(b: &mut Browser, v: &mut u32, jenis: &str, data: Value, status: u16) {
    let mut isi = json!({"jenis":jenis});
    if !data.is_null() {
        isi["data"] = data;
    }
    let hasil = b
        .request(
            API,
            json!({"aksi":"simpan","kelas":1,"versi":*v,"isi":isi}),
            status,
        )
        .await;
    if status == 200 {
        *v += 1;
        assert_eq!(hasil["versi"], *v);
    }
}
fn tes(m: &str, n: Value) -> Value {
    json!({"id":0,"mapel":m,"judul":"Uji","jenis":"Sumatif","bobot":1,"tanggal":"2026-09-12","soal":[],"nilai":{"1":n}})
}
fn murid() -> Value {
    json!({"id":0,"kode":"UJI-1","nama":"ENTRI SIMULASI","aktif":true})
}
#[test]
fn migrasi_tabel_baru_idempoten() {
    for skema in [
        include_str!("schema.sql"),
        include_str!("../../edge/schema.sql"),
    ] {
        let db = Connection::open_in_memory().unwrap();
        db.execute_batch(skema).unwrap();
        for _ in 0..2 {
            db.execute_batch(akademik::SKEMA).unwrap();
        }
        let n: i64 = db
            .query_row("SELECT count(*) FROM ak_baris", [], |r| r.get(0))
            .unwrap();
        assert_eq!(n, 0);
    }
}

#[tokio::test]
async fn batas_peran_dan_pengesahan() {
    let (dir, router, pass) = aplikasi();
    let mut admin = Browser::baru(&router);
    admin.request(API, buka("murid"), 401).await;
    admin.masuk("admin", pass.lines().nth(7).unwrap()).await;
    let mut tanpa_token = admin.clone();
    tanpa_token.csrf.clear();
    tanpa_token.request(API, buka("murid"), 403).await;
    let mut waka = admin.undang("wakakur").await;
    let mut guru = admin.undang("guru").await;
    let mut wali = admin.undang("koordinator").await;
    let mut kepala = admin.undang("kepala").await;
    let g = guru.request("api/session", Value::Null, 200).await["user"]["id"].clone();
    let w = wali.request("api/session", Value::Null, 200).await["user"]["id"].clone();
    for semester in 1..=2 {
        let buat = json!({"aksi":"buat","nama":"ROMBEL UJI","tahun":2026,"semester":semester});
        guru.request(API, buat.clone(), 403).await;
        admin.request(API, buat.clone(), 200).await;
        waka.request(API, buat, 409).await;
    }
    let mut v = 1;
    for b in [&mut guru, &mut wali, &mut kepala] {
        assert_eq!(
            b.request(API, json!({"aksi":"daftar"}), 200).await["kelas"],
            json!([])
        );
        b.request(API, buka("murid"), 404).await;
    }
    for m in ["A", "B"] {
        ubah(&mut waka, &mut v, "mapel", json!(m), 200).await;
    }
    let izin = |akun: &Value, mapel: &str, berikan: bool| json!({"akun":akun,"mapel":mapel,"berikan":berikan});
    ubah(&mut admin, &mut v, "tugas", izin(&g, "A", true), 200).await;
    ubah(&mut waka, &mut v, "tugas", izin(&w, "", true), 200).await;
    guru.request(API, json!({"aksi":"buka","bagian":"murid","kelas":2}), 404)
        .await;
    guru.request(API, buka("akses"), 404).await;
    guru.request(API, buka("rapor"), 404).await;
    guru.request(API, json!({"aksi":"daftar","role":"admin"}), 422)
        .await;
    ubah(&mut guru, &mut v, "tugas", izin(&g, "B", true), 403).await;
    ubah(&mut guru, &mut v, "murid", murid(), 403).await;
    let lama = v;
    ubah(&mut wali, &mut v, "murid", murid(), 200).await;
    ubah(&mut waka, &mut lama.clone(), "murid", murid(), 409).await;
    ubah(&mut admin, &mut v, "murid", murid(), 422).await;
    let pres = json!({"id":0,"tanggal":"2026-09-12","mapel":"A","jp":2,"sampai":3,"materi":"Simulasi","status":{"1":"I"}});
    let mut salah = pres.clone();
    salah["status"] = json!({"2":"S"});
    ubah(&mut guru, &mut v, "presensi", salah, 422).await;
    ubah(&mut wali, &mut v, "presensi", pres.clone(), 403).await;
    ubah(&mut guru, &mut v, "presensi", pres.clone(), 200).await;
    ubah(&mut guru, &mut v, "presensi", pres.clone(), 422).await;
    let soal =
        json!({"id":0,"mapel":"B","topik":"Uji","pertanyaan":"Simulasi","kunci":"UJI-KUNCI"});
    ubah(&mut admin, &mut v, "soal", soal, 200).await;
    let mut beda = tes("A", json!(70));
    beda["soal"] = json!([1]);
    ubah(&mut guru, &mut v, "asesmen", beda, 422).await;
    ubah(&mut guru, &mut v, "asesmen", tes("B", json!(0)), 403).await;
    ubah(&mut guru, &mut v, "asesmen", tes("A", json!(101)), 422).await;
    ubah(&mut waka, &mut v, "asesmen", tes("B", json!(0)), 200).await;
    let mut palsu = tes("A", json!(85));
    palsu["id"] = json!(1);
    ubah(&mut guru, &mut v, "asesmen", palsu, 404).await;
    let terbatas = guru.request(API, buka("asesmen"), 200).await;
    assert_eq!(terbatas["soal"], json!([]));
    assert_eq!(terbatas["asesmen"], json!([]));
    assert_eq!(
        wali.request(API, buka("asesmen"), 200).await["soal"],
        json!([])
    );
    ubah(&mut guru, &mut v, "asesmen", tes("A", Value::Null), 200).await;
    ubah(&mut wali, &mut v, "ajukan", Value::Null, 422).await;
    let mut isi = tes("A", json!(40));
    isi["id"] = json!(2);
    ubah(&mut guru, &mut v, "asesmen", isi, 200).await;
    let mut kedua = tes("A", json!(80));
    kedua["bobot"] = json!(3);
    ubah(&mut guru, &mut v, "asesmen", kedua, 200).await;
    // Arsip harus terlindungi juga di peta status dan nilai, termasuk saat menyunting.
    let mut siswa = murid();
    siswa["id"] = json!(1);
    siswa["aktif"] = json!(false);
    ubah(&mut wali, &mut v, "murid", siswa.clone(), 200).await;
    for (bagian, kolom) in [("presensi", "status"), ("asesmen", "nilai")] {
        let data = guru.request(API, buka(bagian), 200).await;
        assert_eq!(data["murid"], json!([]));
        for rekam in data[bagian].as_array().unwrap() {
            assert_eq!(rekam[kolom], json!({}));
        }
    }
    let mut sunting = tes("A", json!(10));
    sunting["id"] = json!(2);
    let mut hadir = pres;
    hadir["id"] = json!(1);
    for (jenis, kolom, mut entri) in [("presensi", "status", hadir), ("asesmen", "nilai", sunting)]
    {
        ubah(&mut guru, &mut v, jenis, entri.clone(), 404).await;
        entri[kolom] = json!({});
        ubah(&mut guru, &mut v, jenis, entri, 200).await;
    }
    siswa["aktif"] = json!(true);
    ubah(&mut wali, &mut v, "murid", siswa, 200).await;
    let rapor = wali.request(API, buka("rapor"), 200).await;
    assert_eq!(rapor["rapor"][0]["nilai"], json!([70, 0]));
    assert_eq!(rapor["rapor"][0]["jam"], json!([0, 0, 2, 0, 0]));
    kepala.request(API, buka("rapor"), 404).await;
    ubah(&mut wali, &mut v, "ajukan", Value::Null, 200).await;
    kepala.request(API, buka("rapor"), 200).await;
    kepala.request(API, buka("asesmen"), 404).await;
    ubah(&mut waka, &mut v, "sahkan", Value::Null, 403).await;
    ubah(&mut admin, &mut v, "murid", murid(), 403).await;
    ubah(&mut kepala, &mut v, "revisi", json!("Periksa"), 200).await;
    ubah(&mut wali, &mut v, "ajukan", Value::Null, 200).await;
    ubah(&mut kepala, &mut v, "sahkan", Value::Null, 200).await;
    ubah(&mut guru, &mut v, "asesmen", tes("A", json!(40)), 403).await;
    ubah(&mut admin, &mut v, "tugas", izin(&g, "A", false), 200).await;
    guru.request(API, buka("presensi"), 404).await;
    guru.request(
        API,
        json!({"aksi":"cek","kelas":1,"bagian":"presensi"}),
        404,
    )
    .await;
    for path in ["api/board", "api/ajuan"] {
        let umum = wali.request(path, Value::Null, 200).await.to_string();
        assert!(!umum.contains("ENTRI SIMULASI") && !umum.contains("UJI-KUNCI"));
    }
    let db = open(&dir.0.join("uji.sqlite3")).unwrap();
    let n: u32 = db
        .query_row("SELECT count(*) FROM ak_jejak WHERE kelas=1", [], |r| {
            r.get(0)
        })
        .unwrap();
    assert_eq!(n, v);
}
