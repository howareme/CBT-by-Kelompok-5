PRAGMA journal_mode=WAL;
PRAGMA foreign_keys=ON;

CREATE TABLE IF NOT EXISTS pengawas (
    id_pengawas  INTEGER PRIMARY KEY AUTOINCREMENT,
    nama         TEXT    NOT NULL,
    username     TEXT    NOT NULL UNIQUE,
    password     TEXT    NOT NULL,
    kode_reset   TEXT,
    created_at   TEXT    NOT NULL DEFAULT (datetime('now','localtime'))
);

CREATE TABLE IF NOT EXISTS paket_ujian (
    id_paket         INTEGER PRIMARY KEY AUTOINCREMENT,
    id_pengawas      INTEGER NOT NULL REFERENCES pengawas(id_pengawas),
    judul_ujian      TEXT    NOT NULL,
    mata_kuliah      TEXT    NOT NULL,
    durasi           INTEGER NOT NULL DEFAULT 60,
    jumlah_soal      INTEGER NOT NULL DEFAULT 0,
    acak_soal        INTEGER NOT NULL DEFAULT 0,
    tampilkan_kunci  INTEGER NOT NULL DEFAULT 0,
    created_at       TEXT    NOT NULL DEFAULT (datetime('now','localtime'))
);

CREATE TABLE IF NOT EXISTS soal (
    id_soal         INTEGER PRIMARY KEY AUTOINCREMENT,
    id_paket        INTEGER NOT NULL REFERENCES paket_ujian(id_paket) ON DELETE CASCADE,
    jenis           TEXT    NOT NULL DEFAULT 'pg',
    teks_soal       TEXT    NOT NULL,
    gambar          TEXT,
    opsi_a          TEXT,
    opsi_b          TEXT,
    opsi_c          TEXT,
    opsi_d          TEXT,
    opsi_e          TEXT,
    kunci_jawaban   TEXT,
    kunci_teks      TEXT,
    poin            REAL    NOT NULL DEFAULT 1.0,
    urutan          INTEGER NOT NULL DEFAULT 0
);

CREATE TABLE IF NOT EXISTS soal_pilihan (
    id_pilihan   INTEGER PRIMARY KEY AUTOINCREMENT,
    id_soal      INTEGER NOT NULL REFERENCES soal(id_soal) ON DELETE CASCADE,
    teks         TEXT    NOT NULL,
    urutan_benar INTEGER NOT NULL DEFAULT 0
);

CREATE TABLE IF NOT EXISTS sesi_ujian (
    id_sesi      INTEGER PRIMARY KEY AUTOINCREMENT,
    id_paket     INTEGER NOT NULL REFERENCES paket_ujian(id_paket),
    id_pengawas  INTEGER NOT NULL REFERENCES pengawas(id_pengawas),
    kode_ujian   TEXT    NOT NULL UNIQUE,
    status       TEXT    NOT NULL DEFAULT 'aktif',
    waktu_mulai  TEXT    NOT NULL DEFAULT (datetime('now','localtime')),
    waktu_selesai TEXT
);

CREATE TABLE IF NOT EXISTS peserta_ujian (
    id_peserta           INTEGER PRIMARY KEY AUTOINCREMENT,
    id_sesi              INTEGER NOT NULL REFERENCES sesi_ujian(id_sesi),
    nim                  TEXT    NOT NULL,
    nama                 TEXT    NOT NULL,
    status_pengerjaan    TEXT    NOT NULL DEFAULT 'belum',
    status_pelanggaran   TEXT    NOT NULL DEFAULT 'hijau',
    jumlah_pelanggaran   INTEGER NOT NULL DEFAULT 0,
    sisa_waktu           INTEGER NOT NULL DEFAULT 0,
    waktu_mulai          TEXT,
    waktu_terakhir_aktif TEXT,
    catatan_pengawas     TEXT,
    total_waktu_terpental INTEGER NOT NULL DEFAULT 0
);

CREATE TABLE IF NOT EXISTS jawaban_peserta (
    id_jawaban  INTEGER PRIMARY KEY AUTOINCREMENT,
    id_peserta  INTEGER NOT NULL REFERENCES peserta_ujian(id_peserta) ON DELETE CASCADE,
    id_soal     INTEGER NOT NULL REFERENCES soal(id_soal) ON DELETE CASCADE,
    jawaban     TEXT,
    adalah_benar INTEGER,
    skor_persen INTEGER,
    catatan     TEXT,
    ai_skor     INTEGER,
    ai_feedback TEXT,
    ai_status   TEXT,
    ai_error    TEXT,
    UNIQUE(id_peserta, id_soal)
);

CREATE TABLE IF NOT EXISTS hasil_ujian (
    id_hasil            INTEGER PRIMARY KEY AUTOINCREMENT,
    id_peserta          INTEGER NOT NULL UNIQUE REFERENCES peserta_ujian(id_peserta) ON DELETE CASCADE,
    id_sesi             INTEGER NOT NULL REFERENCES sesi_ujian(id_sesi),
    jumlah_benar        INTEGER NOT NULL DEFAULT 0,
    total_soal          INTEGER NOT NULL DEFAULT 0,
    poin_diperoleh      REAL    NOT NULL DEFAULT 0,
    total_poin          REAL    NOT NULL DEFAULT 0,
    nilai               REAL    NOT NULL DEFAULT 0,
    menunggu_penilaian  INTEGER NOT NULL DEFAULT 0,
    durasi_pengerjaan   INTEGER NOT NULL DEFAULT 0,
    jumlah_pelanggaran  INTEGER NOT NULL DEFAULT 0,
    status_akhir        TEXT    NOT NULL DEFAULT 'hijau',
    created_at          TEXT    NOT NULL DEFAULT (datetime('now','localtime'))
);

CREATE TABLE IF NOT EXISTS log_pelanggaran (
    id_log          INTEGER PRIMARY KEY AUTOINCREMENT,
    id_peserta      INTEGER NOT NULL REFERENCES peserta_ujian(id_peserta) ON DELETE CASCADE,
    jenis           TEXT    NOT NULL,
    tindakan        TEXT,
    catatan_pengawas TEXT,
    created_at      TEXT    NOT NULL DEFAULT (datetime('now','localtime'))
);

CREATE TABLE IF NOT EXISTS notifikasi (
    id_notif     INTEGER PRIMARY KEY AUTOINCREMENT,
    id_sesi      INTEGER NOT NULL REFERENCES sesi_ujian(id_sesi),
    id_peserta   INTEGER REFERENCES peserta_ujian(id_peserta),
    pesan        TEXT    NOT NULL,
    sudah_dibaca INTEGER NOT NULL DEFAULT 0,
    created_at   TEXT    NOT NULL DEFAULT (datetime('now','localtime'))
);

INSERT INTO soal_pilihan (id_soal, teks, urutan_benar)
SELECT id_soal, teks, urutan
FROM (
    SELECT id_soal, opsi_a AS teks, 1 AS urutan FROM soal
    UNION ALL SELECT id_soal, opsi_b, 2 FROM soal
    UNION ALL SELECT id_soal, opsi_c, 3 FROM soal
    UNION ALL SELECT id_soal, opsi_d, 4 FROM soal
    UNION ALL SELECT id_soal, opsi_e, 5 FROM soal
) AS opsi_lama
WHERE COALESCE(TRIM(teks), '') != ''
  AND EXISTS (SELECT 1 FROM soal WHERE soal.id_soal = opsi_lama.id_soal AND jenis IN ('pg','pgk'))
  AND NOT EXISTS (SELECT 1 FROM soal_pilihan WHERE soal_pilihan.id_soal = opsi_lama.id_soal);

-- Seed akun pengawas default: admin / admin123
INSERT OR IGNORE INTO pengawas (nama, username, password, kode_reset)
VALUES ('Administrator', 'admin', '$2b$12$LQv3c1yqBwEHPg39i3YaOuGHt3G4j9L8K2m5N7p0R1s4T6v8X9zA2', 'RESETKODE01');
