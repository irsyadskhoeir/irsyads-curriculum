-- SQLite milik Durable Object RuangTim pada Worker baru saja.
CREATE TABLE IF NOT EXISTS people (
  id INTEGER PRIMARY KEY,
  username TEXT NOT NULL UNIQUE COLLATE NOCASE,
  data TEXT NOT NULL CHECK(json_valid(data) AND json_extract(data,'$.id')=id),
  passhash TEXT NOT NULL,
  temporary_until INTEGER NOT NULL DEFAULT 0
);
CREATE TABLE IF NOT EXISTS sessions (
  token_hash TEXT PRIMARY KEY,
  person INTEGER NOT NULL REFERENCES people(id),
  csrf TEXT NOT NULL,
  expires INTEGER NOT NULL
);
CREATE INDEX IF NOT EXISTS account_sessions ON sessions(person);
CREATE TABLE IF NOT EXISTS failures (bucket TEXT NOT NULL, stamp INTEGER NOT NULL DEFAULT(unixepoch()));
CREATE INDEX IF NOT EXISTS login_rate ON failures(stamp);
CREATE TABLE IF NOT EXISTS items (
  id INTEGER PRIMARY KEY,
  kind TEXT NOT NULL CHECK(kind IN ('program','evaluasi','kebutuhan','raker')),
  code TEXT NOT NULL UNIQUE,
  data TEXT NOT NULL CHECK(json_valid(data) AND json_extract(data,'$.id')=id)
);
CREATE TABLE IF NOT EXISTS events (
  id INTEGER PRIMARY KEY,
  entry INTEGER REFERENCES items(id),
  data TEXT NOT NULL CHECK(json_valid(data))
);
CREATE INDEX IF NOT EXISTS timeline ON events(entry,id);
CREATE TABLE IF NOT EXISTS initialized (id INTEGER PRIMARY KEY CHECK(id=1));

-- Ajuan staf beserta jejaknya. Ditambahkan tanpa mengubah tabel di atas.
CREATE TABLE IF NOT EXISTS ajuan (
  id INTEGER PRIMARY KEY,
  data TEXT NOT NULL CHECK(json_valid(data) AND json_extract(data,'$.id')=id)
);
CREATE TABLE IF NOT EXISTS ajuan_log (
  id INTEGER PRIMARY KEY,
  ajuan INTEGER NOT NULL REFERENCES ajuan(id),
  data TEXT NOT NULL CHECK(json_valid(data))
);
CREATE INDEX IF NOT EXISTS jejak_ajuan ON ajuan_log(ajuan,id);
CREATE TABLE IF NOT EXISTS setelan (
  id INTEGER PRIMARY KEY CHECK(id=1),
  data TEXT NOT NULL CHECK(json_valid(data))
);

-- Izin membaca buku. Setiap perubahan menjadi baris baru, jadi riwayatnya tetap ada.
CREATE TABLE IF NOT EXISTS pustaka (
  revisi INTEGER PRIMARY KEY,
  data TEXT NOT NULL CHECK(json_valid(data)),
  oleh INTEGER NOT NULL,
  waktu INTEGER NOT NULL
);

-- Tanda tangan dokumen. Berkas PDF berada di R2 privat, bukan di sini.
CREATE TABLE IF NOT EXISTS ttd (
  id INTEGER PRIMARY KEY,
  kode TEXT NOT NULL UNIQUE,
  cek TEXT NOT NULL UNIQUE,
  data TEXT NOT NULL CHECK(json_valid(data) AND json_extract(data,'$.id')=id)
);
CREATE TABLE IF NOT EXISTS ttd_log (
  id INTEGER PRIMARY KEY,
  ttd INTEGER NOT NULL REFERENCES ttd(id),
  data TEXT NOT NULL CHECK(json_valid(data))
);
CREATE INDEX IF NOT EXISTS ttd_timeline ON ttd_log(ttd,id);

-- Draf jurnal dan buku kerja. Hanya penulis yang dapat membaca isinya.
CREATE TABLE IF NOT EXISTS guru_draf (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  pemilik INTEGER NOT NULL,
  jenis TEXT NOT NULL CHECK(jenis IN ('jurnal','perangkat','hasil-ajar','evaluasi-diri')),
  isi TEXT NOT NULL CHECK(json_valid(isi)),
  revisi INTEGER NOT NULL DEFAULT 1,
  diubah INTEGER NOT NULL DEFAULT(unixepoch())
);
CREATE INDEX IF NOT EXISTS draf_penulis ON guru_draf(pemilik,diubah);
CREATE INDEX IF NOT EXISTS ajuan_jenis_pengaju ON ajuan(json_extract(data,'$.jenis'),json_extract(data,'$.pengaju'),id);
