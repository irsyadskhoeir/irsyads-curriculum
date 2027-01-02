use super::*;
const API: &str = "api/guru";
fn simpan(jenis: &str, isi: Value, kirim: bool) -> Value {
    json!({"aksi":"simpan","id":0,"revisi":0,"jenis":jenis,"isi":isi,"kirim":kirim})
}
fn daftar(ruang: &str) -> Value {
    json!({"aksi":"daftar","ruang":ruang})
}

#[tokio::test]
async fn draf_privat_jurnal_dan_pengesahan_buku() {
    let (_dir, app, pass) = aplikasi();
    let mut admin = Browser::baru(&app);
    admin.request(API, daftar("jurnal"), 401).await;
    admin.masuk("admin", pass.lines().nth(7).unwrap()).await;
    let mut guru = admin.undang("guru").await;
    let mut koor = admin.undang("koordinator").await;
    let mut waka = admin.undang("wakakur").await;
    let mut kepala = admin.undang("kepala").await;
    let mut tanpa = guru.clone();
    tanpa.csrf.clear();
    tanpa.request(API, daftar("jurnal"), 403).await;
    guru.request(
        API,
        json!({"aksi":"daftar","ruang":"jurnal","semua":true}),
        403,
    )
    .await;
    guru.request(
        API,
        json!({"aksi":"daftar","ruang":"buku","pemilik":1}),
        422,
    )
    .await;
    guru.request(API, simpan("piket", json!({}), false), 422)
        .await;
    let mut d = simpan("jurnal", json!({"materi":"DRAF INTERNAL"}), false);
    let awal = guru.request(API, d.clone(), 200).await;
    d["id"] = awal["id"].clone();
    d["revisi"] = awal["revisi"].clone();
    for staf in [&mut admin, &mut koor, &mut waka, &mut kepala] {
        assert_eq!(
            staf.request(API, daftar("jurnal"), 200).await["draf"],
            json!([])
        );
        staf.request(API, d.clone(), 404).await;
        staf.request(API, json!({"aksi":"hapus","id":d["id"],"revisi":1}), 404)
            .await;
        assert!(
            !staf
                .request("api/ajuan", Value::Null, 200)
                .await
                .to_string()
                .contains("DRAF INTERNAL")
        );
    }
    let r = guru.request(API, d.clone(), 200).await;
    guru.request(API, d.clone(), 409).await;
    d["revisi"] = r["revisi"].clone();
    d["kirim"] = json!(true);
    guru.request(API, d.clone(), 422).await;
    assert_eq!(
        guru.request(API, daftar("jurnal"), 200).await["draf"][0]["revisi"],
        2
    );
    d["isi"] = json!({"materi":"Bahasan simulasi","kelas":"Kelas uji","tanggal":"2026-02-30","hadir":"0","sesi":"Pengganti"});
    guru.request(API, d.clone(), 422).await;
    d["isi"]["tanggal"] = json!("2026-10-15");
    let j = guru.request(API, d.clone(), 200).await;
    assert_eq!(j["tahap"], "Tercatat");
    guru.request(API, d, 404).await;
    let carikan =
        json!({"aksi":"daftar","ruang":"jurnal","semua":true,"cari":"bahasan","bulan":"2026-10"});
    let rekap = waka.request(API, carikan, 200).await;
    assert_eq!(rekap["daftar"][0]["isi"]["hadir"], "0");
    assert!(rekap.get("kontak").is_none() && rekap.get("orang").is_none());
    assert_eq!(
        guru.request(API, daftar("jurnal"), 200).await["draf"],
        json!([])
    );
    assert_eq!(
        koor.request(API, daftar("jurnal"), 200).await["daftar"],
        json!([])
    );
    let lama = guru
        .request(
            "api/ajuan",
            json!({"jenis":"jurnal","isi":{"tanggal":"2025-01-01","kelas":"X","materi":"Lama"}}),
            200,
        )
        .await;
    let cari = json!({"aksi":"daftar","ruang":"jurnal","sebelum":lama["id"]});
    assert_eq!(
        guru.request(API, cari, 200).await["daftar"][0]["id"],
        j["id"]
    );
    assert_eq!(
        guru.request(API, daftar("buku"), 200).await["daftar"],
        json!([])
    );
    let mut buku = simpan(
        "perangkat",
        json!({"mapel":"Mapel uji","periode":"Ganjil","tautan":"http://contoh.example"}),
        true,
    );
    guru.request(API, buku.clone(), 422).await;
    buku["isi"]["tautan"] = json!("https://contoh.example/privat");
    let a = guru.request(API, buku, 200).await;
    let path = format!("api/ajuan/{}", a["id"]);
    let putus = |revisi| json!({"aksi":"setuju","revisi":revisi});
    koor.request(&path, Value::Null, 404).await;
    guru.request(&path, putus(1), 403).await;
    kepala.request(&path, putus(1), 403).await;
    assert_eq!(
        waka.request(&path, putus(1), 200).await["tahap"],
        "Menunggu Kepala"
    );
    assert_eq!(
        kepala.request(&path, putus(2), 200).await["tahap"],
        "Disetujui"
    );
    let d = guru
        .request(
            API,
            simpan("evaluasi-diri", json!({"refleksi":"Uji"}), false),
            200,
        )
        .await;
    let hapus = json!({"aksi":"hapus","id":d["id"],"revisi":d["revisi"]});
    guru.request(API, hapus.clone(), 200).await;
    guru.request(API, hapus, 404).await;
    for (k, isi, tahap) in [
        (
            "hasil-ajar",
            json!({"mapel":"Uji","periode":"Ganjil","proses":"Uji","hasil":"Uji"}),
            "Diajukan",
        ),
        (
            "evaluasi-diri",
            json!({"mapel":"Uji","periode":"Ganjil","refleksi":"Uji","lanjut":"Uji"}),
            "Tercatat",
        ),
    ] {
        assert_eq!(
            guru.request(API, simpan(k, isi, true), 200).await["tahap"],
            tahap
        );
    }
    assert_eq!(
        guru.request(API, daftar("buku"), 200).await["daftar"]
            .as_array()
            .unwrap()
            .len(),
        3
    );
}

#[tokio::test]
async fn batas_draf_dan_halaman_jurnal() {
    let (_dir, app, pass) = aplikasi();
    let mut admin = Browser::baru(&app);
    admin.masuk("admin", pass.lines().nth(7).unwrap()).await;
    let d = simpan("jurnal", json!({"materi":"Uji"}), false);
    let mut j = simpan(
        "jurnal",
        json!({"kelas":"Kelas uji","tanggal":"2026-11-01","materi":"Simulasi"}),
        true,
    );
    for _ in 0..30 {
        admin.request(API, d.clone(), 200).await;
        admin.request(API, j.clone(), 200).await;
    }
    admin.request(API, d.clone(), 422).await;
    let halaman = admin.request(API, daftar("jurnal"), 200).await;
    assert_eq!(halaman["lanjut"], false);
    let pertama = &halaman["draf"][0];
    j["id"] = pertama["id"].clone();
    j["revisi"] = pertama["revisi"].clone();
    admin.request(API, j, 200).await;
    admin.request(API, d, 200).await;
    let halaman = admin.request(API, daftar("jurnal"), 200).await;
    assert_eq!(halaman["lanjut"], true);
    assert_eq!(halaman["daftar"].as_array().unwrap().len(), 30);
    let mut cari = daftar("jurnal");
    cari["sebelum"] = halaman["daftar"][29]["id"].clone();
    let akhir = admin.request(API, cari, 200).await;
    assert_eq!(akhir["daftar"].as_array().unwrap().len(), 1);
    assert_eq!(akhir["lanjut"], false);
    assert_eq!(akhir["daftar"][0]["id"], 1);
}
