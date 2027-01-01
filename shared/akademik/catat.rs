use super::*;

fn berikut<T>(baris: &[T], id: u32, kunci: impl Fn(&T) -> u32) -> Result<u32> {
    if id == 0 {
        return Ok(baris.last().map_or(1, |r| kunci(r) + 1));
    }
    if baris.iter().any(|r| kunci(r) == id) {
        Ok(id)
    } else {
        Err(ABSENT)
    }
}

impl Kelas {
    fn tanggal(&self, s: &str) -> Result<()> {
        let format = time::macros::format_description!("[year]-[month]-[day]");
        let t = time::Date::parse(s, format).map_err(|_| bad("Tanggal tidak valid."))?;
        if t.year() != self.tahun + i32::from(self.semester == 2)
            || (u8::from(t.month()) >= 7) != (self.semester == 1)
        {
            return Err(bad(
                "Pilih tanggal di semester ini. Ganjil Juli–Desember, genap Januari–Juni.",
            ));
        }
        Ok(())
    }
    fn murid(&self, db: &impl Simpan, mut m: Murid) -> Result<()> {
        satu_baris(&m.nama, 100)?;
        m.kode.make_ascii_uppercase();
        if m.kode.is_empty()
            || m.kode.len() > 20
            || !m
                .kode
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-')
        {
            return Err(bad(
                "Gunakan kode lokal hingga 20 huruf, angka atau tanda hubung.",
            ));
        }
        let semua = self.baca::<Murid>(db, "murid")?;
        if semua.iter().any(|r| r.kode == m.kode && r.id != m.id) {
            return Err(bad("Kode sudah terdaftar pada kelas ini."));
        }
        if m.id == 0 && semua.len() >= 150 {
            return Err(bad("Kelas telah mencapai batas 150 entri."));
        }
        m.id = berikut(&semua, m.id, |m| m.id)?;
        self.tulis(db, "murid", m.id, &m)
    }
    fn peserta_aktif(&self, db: &impl Simpan) -> Result<BTreeSet<u32>> {
        Ok(self
            .baca::<Murid>(db, "murid")?
            .into_iter()
            .filter(|m| m.aktif)
            .map(|m| m.id)
            .collect())
    }
    fn tepat(&self, db: &impl Simpan, ids: impl Iterator<Item = u32>) -> Result<()> {
        let aktif = self.peserta_aktif(db)?;
        if aktif.is_empty() || aktif != ids.collect::<BTreeSet<_>>() {
            return Err(bad("Isian harus sesuai daftar murid aktif kelas ini."));
        }
        Ok(())
    }
    fn presensi(&self, db: &impl Simpan, mut p: Presensi) -> Result<()> {
        self.tanggal(&p.tanggal)?;
        satu_baris(&p.materi, 180)?;
        if p.jp == 0 || p.sampai < p.jp || p.sampai > 20 {
            return Err(bad("Periksa rentang JP."));
        }
        let daftar = self.baca::<Presensi>(db, "presensi")?;
        if p.id != 0 {
            let lama = daftar
                .iter()
                .find(|s| s.id == p.id && s.mapel == p.mapel)
                .ok_or(ABSENT)?;
            let aktif = self.peserta_aktif(db)?;
            if p.status.keys().any(|id| !aktif.contains(id)) {
                return Err(ABSENT);
            }
            // Riwayat peserta arsip tetap di server, tidak diisi ulang oleh klien.
            for (&id, &v) in &lama.status {
                if !aktif.contains(&id) {
                    p.status.insert(id, v);
                }
            }
            if lama.status.keys().ne(p.status.keys()) {
                return Err(bad("Pertahankan peserta pertemuan asli."));
            }
        } else {
            self.tepat(db, p.status.keys().copied())?;
        }
        if daftar
            .iter()
            .any(|s| s.id != p.id && s.tanggal == p.tanggal && s.jp <= p.sampai && p.jp <= s.sampai)
        {
            return Err(bad(
                "Jam kelas ini sudah memiliki presensi pada tanggal yang dipilih.",
            ));
        }
        p.id = berikut(&daftar, p.id, |r| r.id)?;
        self.tulis(db, "presensi", p.id, &p)
    }
    fn soal(&self, db: &impl Simpan, mut s: Soal) -> Result<()> {
        satu_baris(&s.topik, 100)?;
        teks(&s.pertanyaan, 2000, true)?;
        teks(&s.kunci, 1000, true)?;
        let daftar = self.baca::<Soal>(db, "soal")?;
        if s.id != 0 {
            if !daftar.iter().any(|x| x.id == s.id && x.mapel == s.mapel) {
                return Err(ABSENT);
            }
            if self
                .baca::<Asesmen>(db, "asesmen")?
                .iter()
                .any(|a| a.soal.contains(&s.id))
            {
                return Err(bad("Soal sudah digunakan. Tambah soal baru untuk revisi."));
            }
        }
        s.id = berikut(&daftar, s.id, |x| x.id)?;
        self.tulis(db, "soal", s.id, &s)
    }
    fn asesmen(&self, db: &impl Simpan, mut a: Asesmen) -> Result<()> {
        self.tanggal(&a.tanggal)?;
        satu_baris(&a.judul, 120)?;
        if a.bobot > 100 || a.nilai.values().flatten().any(|n| *n > 100) {
            return Err(bad("Nilai dan bobot harus 0–100."));
        }
        let daftar = self.baca::<Asesmen>(db, "asesmen")?;
        if a.id != 0 {
            let lama = daftar
                .iter()
                .find(|s| s.id == a.id && s.mapel == a.mapel)
                .ok_or(ABSENT)?;
            let aktif = self.peserta_aktif(db)?;
            if a.nilai.keys().any(|id| !aktif.contains(id)) {
                return Err(ABSENT);
            }
            for (&id, &v) in &lama.nilai {
                a.nilai.entry(id).or_insert(v);
            }
        } else {
            self.tepat(db, a.nilai.keys().copied())?;
        }
        let bank = self.baca::<Soal>(db, "soal")?;
        let mut unik = BTreeSet::new();
        if a.soal
            .iter()
            .any(|id| !unik.insert(*id) || !bank.iter().any(|s| s.id == *id && s.mapel == a.mapel))
        {
            return Err(bad("Periksa pilihan soal untuk mata pelajaran ini."));
        }
        a.id = berikut(&daftar, a.id, |r| r.id)?;
        self.tulis(db, "asesmen", a.id, &a)
    }
    fn tugaskan(
        &mut self,
        db: &impl Simpan,
        akun: i64,
        mapel: String,
        berikan: bool,
    ) -> Result<()> {
        self.tugas.retain(|t| !(t.akun == akun && t.mapel == mapel));
        if berikan {
            let staf = db
                .staf()?
                .into_iter()
                .find(|s| s.id == akun && pengajar(s))
                .ok_or(bad("Akun pengajar belum siap."))?;
            if mapel.is_empty() {
                if self.tugas.iter().any(|t| t.mapel.is_empty()) {
                    return Err(bad("Cabut penugasan wali sebelumnya."));
                }
            } else if !self.mapel.contains(&mapel) {
                return Err(ABSENT);
            }
            self.tugas.push(Tugas {
                akun,
                mapel,
                revisi: staf.revision,
            });
        }
        Ok(())
    }
    pub(super) fn ubah(
        &mut self,
        db: &impl Simpan,
        u: &User,
        isi: Perubahan,
    ) -> Result<&'static str> {
        let pengelola = u.manager();
        let wali = pengelola || self.wali(u);
        match isi {
            Perubahan::Tugas {
                akun,
                mapel,
                berikan,
            } if pengelola => {
                self.tugaskan(db, akun, mapel, berikan)?;
                Ok(if berikan {
                    "Memberikan penugasan"
                } else {
                    "Mencabut penugasan"
                })
            }
            Perubahan::Sahkan if u.head() && self.tahap == Tahap::Diajukan => {
                self.tahap = Tahap::Disahkan;
                Ok("Mengesahkan rapor")
            }
            Perubahan::Revisi(alasan) if u.head() && self.terkunci() => {
                teks(&alasan, 350, true)?;
                self.pesan = alasan;
                self.tahap = Tahap::Revisi;
                Ok("Meminta revisi rapor")
            }
            _ if self.terkunci() => Err(FORBID),
            Perubahan::Mapel(nama) if pengelola => {
                satu_baris(&nama, 60)?;
                if self.mapel.len() >= 60
                    || self.mapel.iter().any(|s| s.eq_ignore_ascii_case(&nama))
                {
                    return Err(bad("Mata pelajaran sudah ada atau melebihi batas."));
                }
                self.mapel.push(nama);
                Ok("Menambah mata pelajaran")
            }
            Perubahan::Murid(m) if wali => {
                self.murid(db, m)?;
                Ok("Menyimpan murid")
            }
            Perubahan::Presensi(p) if self.ajar(u, &p.mapel) => {
                self.presensi(db, p)?;
                Ok("Menyimpan presensi")
            }
            Perubahan::Soal(s) if self.ajar(u, &s.mapel) => {
                self.soal(db, s)?;
                Ok("Menyimpan soal")
            }
            Perubahan::Asesmen(a) if self.ajar(u, &a.mapel) => {
                self.asesmen(db, a)?;
                Ok("Menyimpan asesmen")
            }
            Perubahan::Catatan { id, teks: isi } if wali => {
                teks(&isi, 500, false)?;
                if !self
                    .baca::<Murid>(db, "murid")?
                    .iter()
                    .any(|m| m.id == id && m.aktif)
                {
                    return Err(ABSENT);
                }
                self.tulis(db, "catatan", id, &Catatan { id, teks: isi })?;
                Ok("Menyimpan catatan wali")
            }
            Perubahan::Ajukan if wali => {
                if !self.rapor(db)?.1 {
                    return Err(bad(
                        "Lengkapi nilai semua murid aktif untuk setiap mata pelajaran.",
                    ));
                }
                self.tahap = Tahap::Diajukan;
                self.pesan.clear();
                Ok("Mengajukan rapor")
            }
            _ => Err(FORBID),
        }
    }
}
