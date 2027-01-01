use super::*;

/// Nol adalah nilai sah. Nilai yang belum diisi menggagalkan perhitungan.
fn nilai_akhir(tes: &[Asesmen], mapel: &str, id: u32) -> Option<u64> {
    let (mut jumlah, mut bobot) = (0_u64, 0_u64);
    for a in tes.iter().filter(|a| a.mapel == mapel && a.bobot > 0) {
        let nilai = a.nilai.get(&id).copied().flatten()?;
        jumlah += u64::from(nilai) * u64::from(a.bobot);
        bobot += u64::from(a.bobot);
    }
    (bobot > 0).then(|| (jumlah + bobot / 2) / bobot)
}

impl Kelas {
    pub(super) fn rapor(&self, db: &impl Simpan) -> Result<(Vec<Value>, bool)> {
        let tes = self.baca::<Asesmen>(db, "asesmen")?;
        let presensi = self.baca::<Presensi>(db, "presensi")?;
        let catatan = self.baca::<Catatan>(db, "catatan")?;
        let mut hasil = vec![];
        let mut lengkap = !self.mapel.is_empty();
        for m in self
            .baca::<Murid>(db, "murid")?
            .into_iter()
            .filter(|m| m.aktif)
        {
            let nilai = self
                .mapel
                .iter()
                .map(|s| nilai_akhir(&tes, s, m.id))
                .collect::<Vec<_>>();
            lengkap &= nilai.iter().all(Option::is_some);
            let mut jam = [0_u32; 5];
            for p in &presensi {
                if let Some(status) = p.status.get(&m.id) {
                    let i = match status {
                        Hadir::H => 0,
                        Hadir::S => 1,
                        Hadir::I => 2,
                        Hadir::A => 3,
                        Hadir::T => 4,
                    };
                    jam[i] += u32::from(p.sampai - p.jp + 1);
                }
            }
            let catat = catatan
                .iter()
                .find(|c| c.id == m.id)
                .map_or("", |c| c.teks.as_str());
            hasil.push(json!({"murid":m,"nilai":nilai,"jam":jam,"catatan":catat}));
        }
        lengkap &= !hasil.is_empty();
        Ok((hasil, lengkap))
    }
    pub(super) fn lihat(&self, db: &impl Simpan, u: &User, bagian: Bagian) -> Result<Value> {
        let mut v = json!({"kelas":self.ringkas(u)});
        let semua = self.wali(u) || u.manager();
        match bagian {
            Bagian::Akses => {
                let daftar = db.staf()?;
                v["staf"] = json!(
                    daftar
                        .iter()
                        .filter(|s| pengajar(s))
                        .map(|s| json!({"id":s.id,"nama":s.name,"revisi":s.revision}))
                        .collect::<Vec<_>>()
                );
                v["tugas"] = json!(self.tugas);
                v["jejak"]=json!(db.baca::<Value>("SELECT json_object('versi',versi,'aktor',aktor,'tindakan',tindakan,'waktu',waktu) AS data FROM ak_jejak WHERE kelas=? ORDER BY versi DESC LIMIT 30",&[self.id.to_string()])?);
            }
            Bagian::Rapor => {
                let (rapor, lengkap) = self.rapor(db)?;
                v["rapor"] = json!(rapor);
                v["lengkap"] = json!(lengkap);
                v["pesan"] = json!(self.pesan);
                v["keputusan"]=json!(db.baca::<Value>("SELECT json_object('waktu',waktu,'tindakan',tindakan) AS data FROM ak_jejak WHERE kelas=? AND tindakan IN ('Mengajukan rapor','Mengesahkan rapor','Meminta revisi rapor') ORDER BY versi DESC LIMIT 1",&[self.id.to_string()])?.pop());
            }
            _ => {
                let murid = self.baca::<Murid>(db, "murid")?;
                let aktif: BTreeSet<_> = murid.iter().filter(|m| m.aktif).map(|m| m.id).collect();
                v["murid"] = json!(
                    murid
                        .iter()
                        .filter(|m| m.aktif || (semua && bagian == Bagian::Murid))
                        .collect::<Vec<_>>()
                );
                if bagian == Bagian::Presensi {
                    let mut data = self.baca::<Presensi>(db, "presensi")?;
                    for p in &mut data {
                        p.status.retain(|id, _| aktif.contains(id));
                    }
                    v["presensi"] = json!(
                        data.into_iter()
                            .filter(|p| semua || self.ajar(u, &p.mapel))
                            .rev()
                            .collect::<Vec<_>>()
                    );
                }
                if bagian == Bagian::Asesmen {
                    let mut data = self.baca::<Asesmen>(db, "asesmen")?;
                    for a in &mut data {
                        a.nilai.retain(|id, _| aktif.contains(id));
                    }
                    v["asesmen"] = json!(
                        data.into_iter()
                            .filter(|p| semua || self.ajar(u, &p.mapel))
                            .rev()
                            .collect::<Vec<_>>()
                    );
                    // Wali tidak menerima kunci atau soal mapel di luar penugasannya.
                    v["soal"] = json!(
                        self.baca::<Soal>(db, "soal")?
                            .into_iter()
                            .filter(|p| self.ajar(u, &p.mapel))
                            .rev()
                            .collect::<Vec<_>>()
                    );
                }
            }
        }
        Ok(v)
    }
}
