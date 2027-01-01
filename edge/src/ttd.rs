//! Penyimpanan SQLite Durable Object dan penanganan R2 untuk tanda tangan dokumen.
use super::*;
use cap::{CapData, CapGoresan, CapLetak, CapPenanda};
use sha2::{Digest, Sha256};
use ttd_rules::{AksiTtd, BerkasPdf, BuatTtd, DokumenTtd, LogTtd, MAX_PDF_BYTES, TtdLookup};

fn acak_hex(bytes_len: usize) -> Result<String> {
    let mut buf = vec![0u8; bytes_len];
    getrandom::getrandom(&mut buf).map_err(|_| UNAVAILABLE)?;
    Ok(hex::encode(buf))
}

fn sha256_bytes(b: &[u8]) -> String {
    hex::encode(Sha256::digest(b))
}

impl TtdLookup for Board {
    fn active_user(&self, id: i64) -> Result<Option<User>> {
        Ok(self
            .rows::<User>(
                "SELECT data FROM people WHERE id=? AND json_extract(data,'$.active')=1",
                vec![id.into()],
            )?
            .pop())
    }
}

impl Board {
    fn now(&self) -> Result<i64> {
        self.number("SELECT unixepoch() AS n", vec![])
    }

    pub fn ttd_get_doc(&self, id: i64) -> Result<DokumenTtd> {
        self.rows::<DokumenTtd>("SELECT data FROM ttd WHERE id=?", vec![id.into()])?
            .pop()
            .ok_or(ABSENT)
    }

    pub fn ttd_logs(&self, id: i64) -> Result<Vec<LogTtd>> {
        self.rows::<LogTtd>(
            "SELECT data FROM ttd_log WHERE ttd=? ORDER BY id ASC",
            vec![id.into()],
        )
    }

    fn ttd_prev_hash(&self, id: i64) -> Result<String> {
        Ok(self
            .rows::<LogTtd>(
                "SELECT data FROM ttd_log WHERE ttd=? ORDER BY id DESC LIMIT 1",
                vec![id.into()],
            )?
            .pop()
            .map_or_else(ttd_rules::hash_awal_log, |l| l.hash))
    }

    fn ttd_record_log(
        &self,
        u: &User,
        doc: &DokumenTtd,
        aksi: &str,
        catatan: &str,
        sha256: &str,
        waktu: i64,
    ) -> Result<LogTtd> {
        let log_id = self.number("SELECT coalesce(max(id),0)+1 AS n FROM ttd_log", vec![])?;
        let prev = self.ttd_prev_hash(doc.id)?;
        let log = ttd_rules::buat_log(
            log_id, doc.id, waktu, u, aksi, catatan, doc.revisi, sha256, prev,
        );
        self.0.exec(
            "INSERT INTO ttd_log(id,ttd,data) VALUES(?,?,?)",
            vec![
                log_id.into(),
                doc.id.into(),
                serde_json::to_string(&log)?.into(),
            ],
        )?;
        Ok(log)
    }

    pub fn ttd_list(&self, u: &User) -> Result<Value> {
        // Goresan dibuang di SQL (paling banyak enam penanda), jadi tidak ikut dimuat ke memori.
        let semua = i64::from(u.manager() || u.head());
        let docs = self
            .rows::<DokumenTtd>(
                "SELECT json_remove(data,'$.penanda[0].goresan','$.penanda[1].goresan','$.penanda[2].goresan','$.penanda[3].goresan','$.penanda[4].goresan','$.penanda[5].goresan') AS data FROM ttd WHERE ?1=1 OR json_extract(data,'$.pembuat')=?2 OR EXISTS(SELECT 1 FROM json_each(ttd.data,'$.penanda') WHERE json_extract(value,'$.user_id')=?2) ORDER BY id DESC",
                vec![semua.into(), u.id.into()],
            )?
            .into_iter()
            .filter(|d| ttd_rules::boleh_lihat(u, d))
            .map(|d| ttd_rules::ringkas_untuk(&d, u))
            .collect::<Vec<_>>();
        let pengguna = self.rows::<Value>(
            "SELECT json_remove(data,'$.username','$.must_change','$.revision') AS data FROM people WHERE json_extract(data,'$.active')=1 ORDER BY json_extract(data,'$.name')",
            vec![],
        )?;
        Ok(json!({
            "dokumen": docs,
            "pengguna": pengguna,
            "jenis": ttd_rules::JENIS_TTD,
        }))
    }

    pub fn ttd_create(&self, u: &User, body: Value) -> Result<Value> {
        let input: BuatTtd = serde_json::from_value(body)?;
        let id = self.number("SELECT coalesce(max(id),0)+1 AS n FROM ttd", vec![])?;
        let kode = format!("TTD-{id:04}");
        let cek = acak_hex(16)?;
        let waktu = self.now()?;
        let doc = ttd_rules::buat_dokumen(self, u, id, kode, cek, input, waktu)?;
        self.0.exec(
            "INSERT INTO ttd(id,kode,cek,data) VALUES(?,?,?,?)",
            vec![
                doc.id.into(),
                doc.kode.clone().into(),
                doc.cek.clone().into(),
                serde_json::to_string(&doc)?.into(),
            ],
        )?;
        let log = self.ttd_record_log(u, &doc, "Membuat draf", "", "", waktu)?;
        Ok(ttd_rules::detail_untuk(&doc, &[log], u))
    }

    pub fn ttd_detail(&self, u: &User, id: i64) -> Result<Value> {
        let doc = self.ttd_get_doc(id)?;
        if !ttd_rules::boleh_lihat(u, &doc) {
            return Err(ABSENT);
        }
        let logs = self.ttd_logs(id)?;
        Ok(ttd_rules::detail_untuk(&doc, &logs, u))
    }

    pub fn ttd_cek(&self, kode: &str) -> Result<Value> {
        let kode = kode.trim().to_ascii_lowercase();
        if !ttd_rules::kode_cek_sah(&kode) {
            return Err(ABSENT);
        }
        let doc = self
            .rows::<DokumenTtd>("SELECT data FROM ttd WHERE cek=?", vec![kode.into()])?
            .pop()
            .ok_or(ABSENT)?;
        Ok(ttd_rules::tampilan_cek(&doc))
    }
}

fn bangun_cap_data(doc: &DokumenTtd, origin: &str) -> Result<CapData> {
    let asal = doc
        .asal
        .as_ref()
        .ok_or(bad("Berkas dokumen asal belum tersedia."))?;
    let mut penanda = Vec::with_capacity(doc.penanda.len());
    for p in &doc.penanda {
        let letak = p
            .letak
            .as_ref()
            .ok_or(bad("Letak tanda tangan belum lengkap."))?;
        let goresan = p
            .goresan
            .as_ref()
            .ok_or(bad("Goresan tanda tangan belum lengkap."))?;
        penanda.push(CapPenanda {
            urutan: p.urutan,
            nama: p.nama.clone(),
            jabatan: p.jabatan.clone(),
            waktu: p.waktu.unwrap_or(doc.diubah),
            letak: CapLetak {
                halaman: letak.halaman,
                x: letak.x,
                y: letak.y,
                lebar: letak.lebar,
            },
            goresan: CapGoresan {
                garis: goresan.garis.clone(),
                teks: goresan.teks.clone(),
            },
        });
    }
    Ok(CapData {
        kode: doc.kode.clone(),
        judul: doc.judul.clone(),
        jenis: doc.jenis.clone(),
        rujukan: doc.rujukan.clone(),
        sha256_asal: asal.sha256.clone(),
        kode_cek: doc.cek.clone(),
        alamat_cek: format!("{origin}/kurikulum/cek/?k={}", doc.cek),
        penanda,
    })
}

/// Objek R2 tidak dihapus otomatis. Unggahan ulang berkas asal memakai objek yang sama karena kuncinya SHA-256;
/// berkas akhir bisa mendapat objek baru karena waktu pengesahannya berbeda.
fn catat_tanpa_rujukan(id: i64) {
    worker::console_warn!("ttd {id}: objek R2 tersimpan, tetapi pencatatan dibatalkan");
}

async fn simpan_r2_jika_belum_ada(env: &Env, kunci: &str, bytes: Vec<u8>) -> Result<()> {
    let bucket = env.bucket("BAHAN")?;
    if bucket.head(kunci).await?.is_none() {
        bucket.put(kunci, bytes).execute().await?;
    }
    Ok(())
}

impl RuangTim {
    pub(crate) async fn ttd_berkas(
        &self,
        user: &User,
        key: &str,
        csrf: &str,
        id: i64,
        mut req: Request,
    ) -> Result<Response> {
        let ctype = req.headers().get("content-type")?.unwrap_or_default();
        let mime = ctype.split(';').next().unwrap_or_default().trim();
        if !mime.eq_ignore_ascii_case("application/pdf") {
            return Err(bad("Unggah berkas dengan tipe application/pdf."));
        }
        if req
            .headers()
            .get("content-length")?
            .and_then(|v| v.parse::<usize>().ok())
            .is_none_or(|n| n == 0 || n > MAX_PDF_BYTES)
        {
            return Err(bad("Ukuran PDF harus antara 1 byte dan 5 MB."));
        }

        let storage = self.state.storage();
        let db = Board(storage.sql());
        let revisi_awal = {
            let doc = db.ttd_get_doc(id)?;
            if !ttd_rules::boleh_lihat(user, &doc) {
                return Err(ABSENT);
            }
            if doc.pembuat != user.id {
                return Err(FORBID);
            }
            if doc.tahap != "Draf" {
                return Err(bad("Berkas hanya dapat diganti selama tahap Draf."));
            }
            doc.revisi
        };

        let bytes = req.bytes().await?;
        if bytes.is_empty() || bytes.len() > MAX_PDF_BYTES {
            return Err(bad("Ukuran PDF melebihi batas 5 MB."));
        }
        let halaman = cap::periksa_pdf(&bytes).map_err(bad)?;
        let sha256 = sha256_bytes(&bytes);
        let ukuran = bytes.len();
        let kunci = format!("ttd/{id}/asal-{sha256}.pdf");

        simpan_r2_jika_belum_ada(&self.env, &kunci, bytes).await?;

        // Periksa ulang sesi, revisi, dan status draf setelah menunggu R2.
        let mut reason = None;
        let value = storage
            .transaction_sync(|| {
                let outcome = (|| -> Result<Value> {
                    let (fresh, token) = db.active(key)?.ok_or(UNAUTH)?;
                    if fresh.revision != user.revision || token != csrf || fresh.must_change {
                        return Err(UNAUTH);
                    }
                    let mut doc = db.ttd_get_doc(id)?;
                    if !ttd_rules::boleh_lihat(&fresh, &doc) {
                        return Err(ABSENT);
                    }
                    if doc.pembuat != fresh.id {
                        return Err(FORBID);
                    }
                    if doc.revisi != revisi_awal {
                        return Err(CONFLICT);
                    }
                    if doc.tahap != "Draf" {
                        return Err(bad("Berkas hanya dapat diganti selama tahap Draf."));
                    }
                    let waktu = db.now()?;
                    doc.asal = Some(BerkasPdf {
                        sha256: sha256.clone(),
                        ukuran,
                        halaman,
                        kunci_r2: kunci.clone(),
                        diunggah: waktu,
                    });
                    doc.revisi += 1;
                    doc.diubah = waktu;
                    db.0.exec(
                        "UPDATE ttd SET data=? WHERE id=?",
                        vec![serde_json::to_string(&doc)?.into(), id.into()],
                    )?;
                    db.ttd_record_log(
                        &fresh,
                        &doc,
                        "Mengunggah berkas PDF",
                        &format!("{halaman} halaman"),
                        &sha256,
                        waktu,
                    )?;
                    let logs = db.ttd_logs(id)?;
                    Ok(ttd_rules::detail_untuk(&doc, &logs, &fresh))
                })();
                outcome.map_err(|e| {
                    reason = Some(e);
                    worker::Error::RustError("Unggah berkas dibatalkan".into())
                })
            })
            .map_err(|_| {
                catat_tanpa_rujukan(id);
                reason.unwrap_or(UNAVAILABLE)
            })?;
        Ok(Response::from_json(&value)?)
    }

    pub(crate) async fn ttd_pdf(
        &self,
        user: &User,
        key: &str,
        id: i64,
        akhir: bool,
    ) -> Result<Response> {
        let storage = self.state.storage();
        let db = Board(storage.sql());
        let pilih = |u: &User| -> Result<(String, BerkasPdf)> {
            let doc = db.ttd_get_doc(id)?;
            if !ttd_rules::boleh_lihat(u, &doc) {
                return Err(ABSENT);
            }
            let berkas = if akhir { doc.akhir } else { doc.asal }.ok_or(ABSENT)?;
            Ok((doc.kode, berkas))
        };
        let (kode, berkas) = pilih(user)?;
        let obj = self
            .env
            .bucket("BAHAN")?
            .get(&berkas.kunci_r2)
            .execute()
            .await?
            .ok_or(ABSENT)?;
        // Akun, izin, atau berkas dapat berubah selama menunggu R2. Periksa lagi sebelum mengirim isi.
        let (fresh, _) = db.active(key)?.ok_or(UNAUTH)?;
        if fresh.id != user.id || fresh.revision != user.revision || fresh.must_change {
            return Err(UNAUTH);
        }
        if pilih(&fresh)?.1.kunci_r2 != berkas.kunci_r2 {
            return Err(CONFLICT);
        }
        let mut resp = Response::from_stream(obj.body().ok_or(ABSENT)?.stream()?)?;
        let label = if akhir { "akhir" } else { "asal" };
        resp.headers_mut().set("Content-Type", "application/pdf")?;
        resp.headers_mut().set(
            "Content-Disposition",
            &format!("inline; filename=\"{kode}-{label}.pdf\""),
        )?;
        Ok(resp)
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) async fn ttd_aksi(
        &self,
        user: &User,
        key: &str,
        csrf: &str,
        id: i64,
        body: Value,
        origin: &str,
        source: &str,
    ) -> Result<Response> {
        let aksi_req: AksiTtd = serde_json::from_value(body)?;
        let storage = self.state.storage();
        let db = Board(storage.sql());

        let mut sim_doc = db.ttd_get_doc(id)?;
        if !ttd_rules::boleh_lihat(user, &sim_doc) {
            return Err(ABSENT);
        }
        let revisi_awal = sim_doc.revisi;
        let waktu_sim = db.now()?;

        // Validasi aturan dulu sebelum memproses sandi atau R2
        let sim_req = aksi_req.clone();
        let hasil_sim = ttd_rules::terapkan_aksi(&db, user, &mut sim_doc, sim_req, waktu_sim)?;

        if aksi_req.aksi == "tanda" {
            let pwd = aksi_req.password.as_deref().unwrap_or_default();
            db.check_password(&user.username, pwd, source)
                .map_err(|e| {
                    if e.0 == StatusCode::UNAUTHORIZED {
                        bad("Kata sandi akun salah.")
                    } else {
                        e
                    }
                })?;
        }

        // Bila bukan tanda tangan terakhir, commit langsung tanpa R2
        if !hasil_sim.perlu_cap {
            let mut reason = None;
            let value = storage
                .transaction_sync(|| {
                    let outcome = (|| -> Result<Value> {
                        let (fresh, token) = db.active(key)?.ok_or(UNAUTH)?;
                        if fresh.revision != user.revision || token != csrf || fresh.must_change {
                            return Err(UNAUTH);
                        }
                        let mut doc = db.ttd_get_doc(id)?;
                        if !ttd_rules::boleh_lihat(&fresh, &doc) {
                            return Err(ABSENT);
                        }
                        if doc.revisi != revisi_awal {
                            return Err(CONFLICT);
                        }
                        let waktu = db.now()?;
                        let hasil = ttd_rules::terapkan_aksi(
                            &db,
                            &fresh,
                            &mut doc,
                            aksi_req.clone(),
                            waktu,
                        )?;
                        let sha = doc
                            .asal
                            .as_ref()
                            .map_or("", |b| b.sha256.as_str())
                            .to_owned();
                        db.0.exec(
                            "UPDATE ttd SET data=? WHERE id=?",
                            vec![serde_json::to_string(&doc)?.into(), id.into()],
                        )?;
                        db.ttd_record_log(&fresh, &doc, hasil.label, &hasil.catatan, &sha, waktu)?;
                        let logs = db.ttd_logs(id)?;
                        Ok(ttd_rules::detail_untuk(&doc, &logs, &fresh))
                    })();
                    outcome.map_err(|e| {
                        reason = Some(e);
                        worker::Error::RustError("Aksi TTD dibatalkan".into())
                    })
                })
                .map_err(|_| reason.unwrap_or(UNAVAILABLE))?;
            return Ok(Response::from_json(&value)?);
        }

        // Penanda terakhir: ambil PDF asal dari R2, bubuhkan goresan + lembar pengesahan, simpan ke R2
        let asal = sim_doc
            .asal
            .as_ref()
            .ok_or(bad("Berkas dokumen asal belum tersedia."))?
            .clone();
        let cap_data = bangun_cap_data(&sim_doc, origin)?;

        let obj = self
            .env
            .bucket("BAHAN")?
            .get(&asal.kunci_r2)
            .execute()
            .await?
            .ok_or(ABSENT)?;
        let asal_bytes = obj.body().ok_or(ABSENT)?.bytes().await?;
        if sha256_bytes(&asal_bytes) != asal.sha256 {
            return Err(UNAVAILABLE);
        }

        let akhir_bytes = cap::bubuhkan(&asal_bytes, &cap_data).map_err(bad)?;
        let akhir_sha = sha256_bytes(&akhir_bytes);
        let akhir_ukuran = akhir_bytes.len();
        let akhir_halaman = asal.halaman + 1;
        let kunci_akhir = format!("ttd/{id}/akhir-{akhir_sha}.pdf");

        simpan_r2_jika_belum_ada(&self.env, &kunci_akhir, akhir_bytes).await?;

        // Periksa ulang sesi, revisi, dan giliran setelah menunggu R2 sebelum menulis SQLite
        let mut reason = None;
        let value = storage
            .transaction_sync(|| {
                let outcome = (|| -> Result<Value> {
                    let (fresh, token) = db.active(key)?.ok_or(UNAUTH)?;
                    if fresh.revision != user.revision || token != csrf || fresh.must_change {
                        return Err(UNAUTH);
                    }
                    let mut doc = db.ttd_get_doc(id)?;
                    if !ttd_rules::boleh_lihat(&fresh, &doc) {
                        return Err(ABSENT);
                    }
                    if doc.revisi != revisi_awal {
                        return Err(CONFLICT);
                    }
                    // Sama dengan waktu yang sudah tercetak di lembar pengesahan.
                    let waktu = waktu_sim;
                    let hasil =
                        ttd_rules::terapkan_aksi(&db, &fresh, &mut doc, aksi_req.clone(), waktu)?;
                    if !hasil.perlu_cap {
                        return Err(CONFLICT);
                    }
                    doc.akhir = Some(BerkasPdf {
                        sha256: akhir_sha.clone(),
                        ukuran: akhir_ukuran,
                        halaman: akhir_halaman,
                        kunci_r2: kunci_akhir.clone(),
                        diunggah: waktu,
                    });
                    // Goresan tidak disimpan mentah setelah disematkan pada PDF akhir
                    ttd_rules::hapus_goresan(&mut doc);
                    db.0.exec(
                        "UPDATE ttd SET data=? WHERE id=?",
                        vec![serde_json::to_string(&doc)?.into(), id.into()],
                    )?;
                    db.ttd_record_log(
                        &fresh,
                        &doc,
                        hasil.label,
                        &hasil.catatan,
                        &akhir_sha,
                        waktu,
                    )?;
                    let logs = db.ttd_logs(id)?;
                    Ok(ttd_rules::detail_untuk(&doc, &logs, &fresh))
                })();
                outcome.map_err(|e| {
                    reason = Some(e);
                    worker::Error::RustError("Pengesahan TTD dibatalkan".into())
                })
            })
            .map_err(|_| {
                catat_tanpa_rujukan(id);
                reason.unwrap_or(UNAVAILABLE)
            })?;
        Ok(Response::from_json(&value)?)
    }
}
