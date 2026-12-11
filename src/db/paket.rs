use anyhow::Result;
use crate::models::paket::PaketUjian;
use super::Db;

pub async fn list_by_pengawas(db: &Db, id_pengawas: i64) -> Result<Vec<PaketUjian>> {
    db.call(move |conn| {
        let mut stmt = conn.prepare(
            "SELECT id_paket,id_pengawas,judul_ujian,mata_kuliah,durasi,
                    (SELECT COUNT(*) FROM soal WHERE id_paket=p.id_paket) as jumlah_soal,
                    acak_soal,tampilkan_kunci,created_at
             FROM paket_ujian p WHERE id_pengawas=?1 ORDER BY created_at DESC"
        )?;
        let rows = stmt.query_map(rusqlite::params![id_pengawas], |row| {
            Ok(PaketUjian {
                id_paket: row.get(0)?,
                id_pengawas: row.get(1)?,
                judul_ujian: row.get(2)?,
                mata_kuliah: row.get(3)?,
                durasi: row.get(4)?,
                jumlah_soal: row.get(5)?,
                acak_soal: row.get(6)?,
                tampilkan_kunci: row.get(7)?,
                created_at: row.get(8)?,
            })
        })?;
        let mut result = Vec::new();
        for r in rows { result.push(r?); }
        Ok(result)
    })
    .await
    .map_err(anyhow::Error::from)
}

pub async fn find(db: &Db, id_paket: i64) -> Result<Option<PaketUjian>> {
    db.call(move |conn| {
        let mut stmt = conn.prepare(
            "SELECT id_paket,id_pengawas,judul_ujian,mata_kuliah,durasi,
                    (SELECT COUNT(*) FROM soal WHERE id_paket=p.id_paket),
                    acak_soal,tampilkan_kunci,created_at
             FROM paket_ujian p WHERE id_paket=?1"
        )?;
        let mut rows = stmt.query(rusqlite::params![id_paket])?;
        if let Some(row) = rows.next()? {
            Ok(Some(PaketUjian {
                id_paket: row.get(0)?,
                id_pengawas: row.get(1)?,
                judul_ujian: row.get(2)?,
                mata_kuliah: row.get(3)?,
                durasi: row.get(4)?,
                jumlah_soal: row.get(5)?,
                acak_soal: row.get(6)?,
                tampilkan_kunci: row.get(7)?,
                created_at: row.get(8)?,
            }))
        } else {
            Ok(None)
        }
    })
    .await
    .map_err(anyhow::Error::from)
}

pub async fn find_owned(db: &Db, id_paket: i64, id_pengawas: i64) -> Result<Option<PaketUjian>> {
    db.call(move |conn| {
        let mut stmt = conn.prepare(
            "SELECT id_paket,id_pengawas,judul_ujian,mata_kuliah,durasi,
                    (SELECT COUNT(*) FROM soal WHERE id_paket=p.id_paket),
                    acak_soal,tampilkan_kunci,created_at
             FROM paket_ujian p WHERE id_paket=?1 AND id_pengawas=?2"
        )?;
        let mut rows = stmt.query(rusqlite::params![id_paket, id_pengawas])?;
        if let Some(row) = rows.next()? {
            Ok(Some(PaketUjian {
                id_paket: row.get(0)?,
                id_pengawas: row.get(1)?,
                judul_ujian: row.get(2)?,
                mata_kuliah: row.get(3)?,
                durasi: row.get(4)?,
                jumlah_soal: row.get(5)?,
                acak_soal: row.get(6)?,
                tampilkan_kunci: row.get(7)?,
                created_at: row.get(8)?,
            }))
        } else {
            Ok(None)
        }
    })
    .await
    .map_err(anyhow::Error::from)
}

pub async fn insert(
    db: &Db,
    id_pengawas: i64,
    judul: String,
    mapel: String,
    durasi: i64,
    acak: i64,
    kunci: i64,
) -> Result<i64> {
    db.call(move |conn| {
        conn.execute(
            "INSERT INTO paket_ujian(id_pengawas,judul_ujian,mata_kuliah,durasi,jumlah_soal,acak_soal,tampilkan_kunci)
             VALUES(?1,?2,?3,?4,0,?5,?6)",
            rusqlite::params![id_pengawas, judul, mapel, durasi, acak, kunci],
        )?;
        Ok(conn.last_insert_rowid())
    })
    .await
    .map_err(anyhow::Error::from)
}

pub async fn update(
    db: &Db,
    id_paket: i64,
    id_pengawas: i64,
    judul: String,
    mapel: String,
    durasi: i64,
    acak: i64,
    kunci: i64,
) -> Result<()> {
    db.call(move |conn| {
        conn.execute(
            "UPDATE paket_ujian SET judul_ujian=?1,mata_kuliah=?2,durasi=?3,acak_soal=?4,tampilkan_kunci=?5
             WHERE id_paket=?6 AND id_pengawas=?7",
            rusqlite::params![judul, mapel, durasi, acak, kunci, id_paket, id_pengawas],
        )?;
        Ok(())
    })
    .await
    .map_err(anyhow::Error::from)
}

#[derive(Debug, PartialEq, Eq)]
pub enum DeleteOutcome {
    Deleted,
    NotFound,
    HasSesi,
}

pub async fn delete(db: &Db, id_paket: i64, id_pengawas: i64) -> Result<DeleteOutcome> {
    db.call(move |conn| {
        let tx = conn.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
        let owned: bool = tx.query_row(
            "SELECT EXISTS(SELECT 1 FROM paket_ujian WHERE id_paket=?1 AND id_pengawas=?2)",
            rusqlite::params![id_paket, id_pengawas],
            |row| row.get(0),
        )?;
        if !owned {
            return Ok(DeleteOutcome::NotFound);
        }

        let has_sesi: bool = tx.query_row(
            "SELECT EXISTS(SELECT 1 FROM sesi_ujian WHERE id_paket=?1)",
            rusqlite::params![id_paket],
            |row| row.get(0),
        )?;
        if has_sesi {
            return Ok(DeleteOutcome::HasSesi);
        }

        tx.execute(
            "DELETE FROM paket_ujian WHERE id_paket=?1 AND id_pengawas=?2",
            rusqlite::params![id_paket, id_pengawas],
        )?;
        tx.commit()?;
        Ok(DeleteOutcome::Deleted)
    })
    .await
    .map_err(anyhow::Error::from)
}

pub async fn has_sesi(db: &Db, id_paket: i64) -> Result<bool> {
    db.call(move |conn| {
        let n: i64 = conn.query_row(
            "SELECT COUNT(*) FROM sesi_ujian WHERE id_paket=?1",
            rusqlite::params![id_paket],
            |r| r.get(0),
        )?;
        Ok(n > 0)
    })
    .await
    .map_err(anyhow::Error::from)
}

#[cfg(test)]
mod tests {
    use super::*;

    async fn database_with_package() -> (Db, i64) {
        let db = Db::open_in_memory().await.unwrap();
        crate::db::run_migrations(&db).await.unwrap();
        let id_paket = insert(&db, 1, "Ujian".into(), "Mapel".into(), 60, 0, 0)
            .await
            .unwrap();
        db.call(move |conn| {
            conn.execute(
                "INSERT INTO soal(id_paket,teks_soal) VALUES(?1,'Soal contoh')",
                rusqlite::params![id_paket],
            )?;
            Ok(())
        })
        .await
        .unwrap();
        (db, id_paket)
    }

    #[tokio::test]
    async fn deletes_unused_package_and_questions() {
        let (db, id_paket) = database_with_package().await;

        assert_eq!(delete(&db, id_paket, 1).await.unwrap(), DeleteOutcome::Deleted);
        let package_count: i64 = db.call(|conn| {
            let count = conn.query_row("SELECT COUNT(*) FROM paket_ujian", [], |row| row.get(0))?;
            Ok(count)
        }).await.unwrap();
        let question_count: i64 = db.call(|conn| {
            let count = conn.query_row("SELECT COUNT(*) FROM soal", [], |row| row.get(0))?;
            Ok(count)
        }).await.unwrap();
        assert_eq!(package_count, 0);
        assert_eq!(question_count, 0);
    }

    #[tokio::test]
    async fn prevents_deleting_package_with_session_history() {
        let (db, id_paket) = database_with_package().await;
        db.call(move |conn| {
            conn.execute(
                "INSERT INTO sesi_ujian(id_paket,id_pengawas,kode_ujian) VALUES(?1,1,'UJIAN123')",
                rusqlite::params![id_paket],
            )?;
            Ok(())
        })
        .await
        .unwrap();

        assert_eq!(delete(&db, id_paket, 1).await.unwrap(), DeleteOutcome::HasSesi);
        let package_count: i64 = db.call(|conn| {
            let count = conn.query_row("SELECT COUNT(*) FROM paket_ujian", [], |row| row.get(0))?;
            Ok(count)
        }).await.unwrap();
        assert_eq!(package_count, 1);
    }
}
