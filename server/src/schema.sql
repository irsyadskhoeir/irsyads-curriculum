CREATE TABLE IF NOT EXISTS users(
 id INTEGER PRIMARY KEY,
 username TEXT NOT NULL UNIQUE COLLATE NOCASE,
 name TEXT NOT NULL,
 role TEXT NOT NULL CHECK(role IN ('admin','kepala','wakakur','koordinator','guru')),
 active INTEGER NOT NULL DEFAULT 1 CHECK(active IN (0,1)),
 must_change INTEGER NOT NULL DEFAULT 1,
 passhash TEXT NOT NULL,
 revision INTEGER NOT NULL DEFAULT 1,
 updated INTEGER NOT NULL DEFAULT (unixepoch())
);
CREATE TABLE IF NOT EXISTS sessions(
 token_hash TEXT PRIMARY KEY,
 user_id INTEGER NOT NULL REFERENCES users(id),
 csrf TEXT NOT NULL,
 expires INTEGER NOT NULL
);
CREATE INDEX IF NOT EXISTS session_user ON sessions(user_id);
CREATE TABLE IF NOT EXISTS failures(
 bucket TEXT NOT NULL, stamp INTEGER NOT NULL DEFAULT (unixepoch())
);
CREATE INDEX IF NOT EXISTS failure_time ON failures(stamp);
CREATE TABLE IF NOT EXISTS entries(
 id INTEGER PRIMARY KEY,
 kind TEXT NOT NULL CHECK(kind IN ('program','evaluasi','kebutuhan','raker')),
 code TEXT NOT NULL UNIQUE,
 data TEXT NOT NULL CHECK(json_valid(data)),
 source TEXT CHECK(source IS NULL OR json_valid(source)),
 stage TEXT NOT NULL DEFAULT 'Draf' CHECK(stage IN ('Draf','Diajukan','Perlu revisi','Disetujui')),
 creator INTEGER REFERENCES users(id),
 updated_by INTEGER REFERENCES users(id),
 updated INTEGER NOT NULL DEFAULT (unixepoch()),
 revision INTEGER NOT NULL DEFAULT 1
);
CREATE INDEX IF NOT EXISTS entries_kind ON entries(kind);
CREATE TABLE IF NOT EXISTS events(
 id INTEGER PRIMARY KEY, entry INTEGER REFERENCES entries(id),
 actor INTEGER NOT NULL REFERENCES users(id),
 actor_role TEXT NOT NULL, action TEXT NOT NULL,
 note TEXT NOT NULL DEFAULT '', version INTEGER NOT NULL,
 snapshot TEXT, stamp INTEGER NOT NULL DEFAULT (unixepoch())
);
CREATE INDEX IF NOT EXISTS entry_events ON events(entry,id);
CREATE TABLE IF NOT EXISTS markers(name TEXT PRIMARY KEY, version INTEGER NOT NULL);
CREATE TABLE IF NOT EXISTS followups(
 entry INTEGER PRIMARY KEY REFERENCES entries(id),
 percent INTEGER NOT NULL CHECK(percent BETWEEN 0 AND 100),
 report TEXT NOT NULL
);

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
