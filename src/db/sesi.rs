use anyhow::Result;
use crate::models::sesi::{SesiUjian, SesiWithPaket};
use super::Db;

fn map_sesi(row: &rusqlite::Row<'_>) -> rusqlite::Result<SesiUjian> {
    Ok(SesiUjian {
        id_sesi: row.get(0)?,
        id_paket: row.get(1)?,
        id_pengawas: row.get(2)?,
        kode_ujian: row.get(3)?,
        status: row.get(4)?,
        waktu_mulai: row.get(5)?,
        waktu_selesai: row.get(6)?,
    })
}

fn map_sesi_with_paket(row: &rusqlite::Row<'_>) -> rusqlite::Result<SesiWithPaket> {
    Ok(SesiWithPaket {
        id_sesi: row.get(0)?,
        id_paket: row.get(1)?,
        id_pengawas: row.get(2)?,
        kode_ujian: row.get(3)?,
        status: row.get(4)?,
        waktu_mulai: row.get(5)?,
        waktu_selesai: row.get(6)?,
        judul_ujian: row.get(7)?,
        mata_kuliah: row.get(8)?,
        durasi: row.get(9)?,
        acak_soal: row.get(10)?,
        tampilkan_kunci: row.get(11)?,
        jumlah_soal: row.get(12)?,
    })
}

pub async fn insert(db: &Db, id_paket: i64, id_pengawas: i64, kode: String) -> Result<i64> {
    db.call(move |conn| {
        conn.execute(
            "INSERT INTO sesi_ujian(id_paket,id_pengawas,kode_ujian) VALUES(?1,?2,?3)",
            rusqlite::params![id_paket, id_pengawas, kode],
        )?;
        Ok(conn.last_insert_rowid())
    })
    .await
    .map_err(anyhow::Error::from)
}

pub async fn find_with_paket(db: &Db, id_sesi: i64) -> Result<Option<SesiWithPaket>> {
    db.call(move |conn| {
        let mut stmt = conn.prepare(
            "SELECT s.id_sesi,s.id_paket,s.id_pengawas,s.kode_ujian,s.status,s.waktu_mulai,s.waktu_selesai,
                    p.judul_ujian,p.mata_kuliah,p.durasi,p.acak_soal,p.tampilkan_kunci,
                    (SELECT COUNT(*) FROM soal WHERE id_paket=p.id_paket) as jumlah_soal
             FROM sesi_ujian s JOIN paket_ujian p ON p.id_paket=s.id_paket WHERE s.id_sesi=?1"
        )?;
        let mut rows = stmt.query(rusqlite::params![id_sesi])?;
        Ok(rows.next()?.map(|r| map_sesi_with_paket(r).unwrap()))
    })
    .await
    .map_err(anyhow::Error::from)
}

pub async fn find_with_paket_owned(
    db: &Db,
    id_sesi: i64,
    id_pengawas: i64,
) -> Result<Option<SesiWithPaket>> {
    db.call(move |conn| {
        let mut stmt = conn.prepare(
            "SELECT s.id_sesi,s.id_paket,s.id_pengawas,s.kode_ujian,s.status,s.waktu_mulai,s.waktu_selesai,
                    p.judul_ujian,p.mata_kuliah,p.durasi,p.acak_soal,p.tampilkan_kunci,
                    (SELECT COUNT(*) FROM soal WHERE id_paket=p.id_paket)
             FROM sesi_ujian s JOIN paket_ujian p ON p.id_paket=s.id_paket
             WHERE s.id_sesi=?1 AND s.id_pengawas=?2"
        )?;
        let mut rows = stmt.query(rusqlite::params![id_sesi, id_pengawas])?;
        Ok(rows.next()?.map(|r| map_sesi_with_paket(r).unwrap()))
    })
    .await
    .map_err(anyhow::Error::from)
}

pub async fn find_by_kode_aktif(db: &Db, kode: String) -> Result<Option<SesiWithPaket>> {
    db.call(move |conn| {
        let mut stmt = conn.prepare(
            "SELECT s.id_sesi,s.id_paket,s.id_pengawas,s.kode_ujian,s.status,s.waktu_mulai,s.waktu_selesai,
                    p.judul_ujian,p.mata_kuliah,p.durasi,p.acak_soal,p.tampilkan_kunci,
                    (SELECT COUNT(*) FROM soal WHERE id_paket=p.id_paket)
             FROM sesi_ujian s JOIN paket_ujian p ON p.id_paket=s.id_paket
             WHERE s.kode_ujian=?1 AND s.status='aktif'"
        )?;
        let mut rows = stmt.query(rusqlite::params![kode])?;
        Ok(rows.next()?.map(|r| map_sesi_with_paket(r).unwrap()))
    })
    .await
    .map_err(anyhow::Error::from)
}

pub async fn list_by_pengawas(db: &Db, id_pengawas: i64) -> Result<Vec<SesiWithPaket>> {
    db.call(move |conn| {
        let mut stmt = conn.prepare(
            "SELECT s.id_sesi,s.id_paket,s.id_pengawas,s.kode_ujian,s.status,s.waktu_mulai,s.waktu_selesai,
                    p.judul_ujian,p.mata_kuliah,p.durasi,p.acak_soal,p.tampilkan_kunci,
                    (SELECT COUNT(*) FROM soal WHERE id_paket=p.id_paket)
             FROM sesi_ujian s JOIN paket_ujian p ON p.id_paket=s.id_paket
             WHERE s.id_pengawas=?1 ORDER BY s.waktu_mulai DESC LIMIT 20"
        )?;
        let rows = stmt.query_map(rusqlite::params![id_pengawas], |r| map_sesi_with_paket(r))?;
        let mut result = Vec::new();
        for r in rows { result.push(r?); }
        Ok(result)
    })
    .await
    .map_err(anyhow::Error::from)
}

pub async fn list_all_by_pengawas(db: &Db, id_pengawas: i64) -> Result<Vec<SesiWithPaket>> {
    db.call(move |conn| {
        let mut stmt = conn.prepare(
            "SELECT s.id_sesi,s.id_paket,s.id_pengawas,s.kode_ujian,s.status,s.waktu_mulai,s.waktu_selesai,
                    p.judul_ujian,p.mata_kuliah,p.durasi,p.acak_soal,p.tampilkan_kunci,
                    (SELECT COUNT(*) FROM soal WHERE id_paket=p.id_paket)
             FROM sesi_ujian s JOIN paket_ujian p ON p.id_paket=s.id_paket
             WHERE s.id_pengawas=?1 ORDER BY s.waktu_mulai DESC"
        )?;
        let rows = stmt.query_map(rusqlite::params![id_pengawas], |r| map_sesi_with_paket(r))?;
        let mut result = Vec::new();
        for r in rows { result.push(r?); }
        Ok(result)
    })
    .await
    .map_err(anyhow::Error::from)
}

pub async fn selesai(db: &Db, id_sesi: i64) -> Result<()> {
    db.call(move |conn| {
        conn.execute(
            "UPDATE sesi_ujian SET status='selesai', waktu_selesai=datetime('now','localtime') WHERE id_sesi=?1",
            rusqlite::params![id_sesi],
        )?;
        Ok(())
    })
    .await
    .map_err(anyhow::Error::from)
}

pub async fn delete(db: &Db, id_sesi: i64, id_pengawas: i64) -> Result<()> {
    db.call(move |conn| {
        conn.execute(
            "DELETE FROM sesi_ujian WHERE id_sesi=?1 AND id_pengawas=?2",
            rusqlite::params![id_sesi, id_pengawas],
        )?;
        Ok(())
    })
    .await
    .map_err(anyhow::Error::from)
}

pub async fn recent_by_pengawas(db: &Db, id_pengawas: i64, limit: i64) -> Result<Vec<SesiWithPaket>> {
    db.call(move |conn| {
        let mut stmt = conn.prepare(
            "SELECT s.id_sesi,s.id_paket,s.id_pengawas,s.kode_ujian,s.status,s.waktu_mulai,s.waktu_selesai,
                    p.judul_ujian,p.mata_kuliah,p.durasi,p.acak_soal,p.tampilkan_kunci,
                    (SELECT COUNT(*) FROM soal WHERE id_paket=p.id_paket)
             FROM sesi_ujian s JOIN paket_ujian p ON p.id_paket=s.id_paket
             WHERE s.id_pengawas=?1 ORDER BY s.waktu_mulai DESC LIMIT ?2"
        )?;
        let rows = stmt.query_map(rusqlite::params![id_pengawas, limit], |r| map_sesi_with_paket(r))?;
        let mut result = Vec::new();
        for r in rows { result.push(r?); }
        Ok(result)
    })
    .await
    .map_err(anyhow::Error::from)
}
