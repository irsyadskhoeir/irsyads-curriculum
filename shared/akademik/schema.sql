CREATE TABLE IF NOT EXISTS ak_kelas (
  id INTEGER PRIMARY KEY,
  data TEXT NOT NULL CHECK(json_valid(data) AND json_extract(data,'$.id')=id)
);
CREATE UNIQUE INDEX IF NOT EXISTS ak_periode ON ak_kelas (
  json_extract(data,'$.tahun'), json_extract(data,'$.semester'), json_extract(data,'$.nama') COLLATE NOCASE
);
CREATE TABLE IF NOT EXISTS ak_baris (
  kelas INTEGER NOT NULL REFERENCES ak_kelas(id),
  jenis TEXT NOT NULL CHECK(jenis IN ('murid','presensi','soal','asesmen','catatan')),
  id INTEGER NOT NULL,
  data TEXT NOT NULL CHECK(json_valid(data) AND json_extract(data,'$.id')=id),
  PRIMARY KEY(kelas,jenis,id)
);
CREATE TABLE IF NOT EXISTS ak_jejak (
  kelas INTEGER NOT NULL REFERENCES ak_kelas(id),
  versi INTEGER NOT NULL,
  aktor INTEGER NOT NULL,
  tindakan TEXT NOT NULL,
  waktu INTEGER NOT NULL DEFAULT(unixepoch()),
  PRIMARY KEY(kelas,versi)
);
