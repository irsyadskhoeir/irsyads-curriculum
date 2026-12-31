# Peta situs yang tayang

Situs lama di `https://curriculum.irsyads.com` masih HTML dan JavaScript. Halaman di bawah ini perlu dibangun ulang dengan Rust. Pakai situs lama sebagai rujukan fungsi. Jangan menyalin data orang ke repo ini.

## Tahap 1: halaman umum

- [x] Kerangka situs, alamat, tema, dan pengemas
- [x] Kalender akademik baru dari Master v4.3, status usulan
- [x] Indeks SOP R36a, rincian dalam paket internal
- [x] Beranda (`index.html`)
- [ ] Jadwal mengajar (`jadwal.html`), tanpa nama guru
- [ ] Dokumen kurikulum (katalog selesai, halaman KOM terpisah belum dipindah) (`kom.html`, `buku-kurikulum.html`)
- [ ] Struktur dan KKTP (`struktur.html`)
- [ ] Kokurikuler (`kokurikuler.html`)
- [ ] Program unggulan (`unggulan.html`, `program.html`)

## Tahap 2: halaman yang memerlukan akun

Jangan mulai sebelum pemilik menetapkan aturan akses dan server.

- [ ] Klinik pembelajaran (`klinik.html`)
- [ ] Info murid dan data murid (`info-murid.html`, `murid.html`)
- [ ] Presensi dan jurnal (`presensi.html`)
- [ ] Perkembangan murid (`karakter.html`)
- [ ] Rapor dan leger (`rapor.html`)
- [ ] Asesmen dan bank soal (`asesmen.html`)
- [ ] Buku kerja guru (`buku-kerja.html`)
- [ ] Admin kurikulum (`admin.html`)

## Ruang kerja yang ditambahkan

Login staf, program, evaluasi, kebutuhan dan hasil raker menggunakan layanan Rust khusus. Cakupan dan perannya ada di [panduan ruang tim](RUANG_TIM.md). Modul data murid tidak termasuk dalam perubahan ini.
