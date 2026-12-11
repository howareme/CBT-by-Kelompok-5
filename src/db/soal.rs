use anyhow::Result;
use crate::models::soal::{Soal, SoalPilihan};
use super::Db;

fn map_soal(row: &rusqlite::Row<'_>) -> rusqlite::Result<Soal> {
    Ok(Soal {
        id_soal: row.get(0)?,
        id_paket: row.get(1)?,
        jenis: row.get(2)?,
        teks_soal: row.get(3)?,
        gambar: row.get(4)?,
        opsi_a: row.get(5)?,
        opsi_b: row.get(6)?,
        opsi_c: row.get(7)?,
        opsi_d: row.get(8)?,
        opsi_e: row.get(9)?,
        kunci_jawaban: row.get(10)?,
        kunci_teks: row.get(11)?,
        poin: row.get(12)?,
        urutan: row.get(13)?,
    })
}

pub async fn list_by_paket(db: &Db, id_paket: i64) -> Result<Vec<Soal>> {
    db.call(move |conn| {
        let mut stmt = conn.prepare(
            "SELECT id_soal,id_paket,jenis,teks_soal,gambar,opsi_a,opsi_b,opsi_c,opsi_d,opsi_e,
                    kunci_jawaban,kunci_teks,poin,urutan
             FROM soal WHERE id_paket=?1 ORDER BY urutan,id_soal"
        )?;
        let rows = stmt.query_map(rusqlite::params![id_paket], map_soal)?;
        let mut result = Vec::new();
        for r in rows { result.push(r?); }
        Ok(result)
    })
    .await
    .map_err(anyhow::Error::from)
}

pub async fn list_by_paket_shuffled(db: &Db, id_paket: i64, seed: i64) -> Result<Vec<Soal>> {
    // SQLite doesn't have seeded RAND; we do in-process shuffle
    let mut soal = list_by_paket(db, id_paket).await?;
    // Simple seeded shuffle using seed as starting value
    let n = soal.len();
    if n > 1 {
        let mut s = seed as u64;
        for i in (1..n).rev() {
            s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            let j = (s >> 33) as usize % (i + 1);
            soal.swap(i, j);
        }
    }
    Ok(soal)
}

pub async fn find(db: &Db, id_soal: i64) -> Result<Option<Soal>> {
    db.call(move |conn| {
        let mut stmt = conn.prepare(
            "SELECT id_soal,id_paket,jenis,teks_soal,gambar,opsi_a,opsi_b,opsi_c,opsi_d,opsi_e,
                    kunci_jawaban,kunci_teks,poin,urutan
             FROM soal WHERE id_soal=?1"
        )?;
        let mut rows = stmt.query(rusqlite::params![id_soal])?;
        Ok(rows.next()?.map(|r| map_soal(r).unwrap()))
    })
    .await
    .map_err(anyhow::Error::from)
}

pub async fn insert(
    db: &Db,
    id_paket: i64,
    jenis: String,
    teks: String,
    opsi_a: String,
    opsi_b: String,
    opsi_c: String,
    opsi_d: String,
    opsi_e: String,
    kunci: String,
    kunci_teks: String,
    poin: f64,
) -> Result<i64> {
    let pilihan = [opsi_a.clone(), opsi_b.clone(), opsi_c.clone(), opsi_d.clone(), opsi_e.clone()];
    db.call(move |conn| {
        conn.execute(
            "INSERT INTO soal(id_paket,jenis,teks_soal,opsi_a,opsi_b,opsi_c,opsi_d,opsi_e,kunci_jawaban,kunci_teks,poin)
             VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11)",
            rusqlite::params![id_paket,jenis,teks,opsi_a,opsi_b,opsi_c,opsi_d,opsi_e,kunci,kunci_teks,poin],
        )?;
        let id_soal = conn.last_insert_rowid();
        for (index, teks) in pilihan.iter().enumerate().filter(|(_, teks)| !teks.trim().is_empty()) {
            conn.execute(
                "INSERT INTO soal_pilihan(id_soal,teks,urutan_benar) VALUES(?1,?2,?3)",
                rusqlite::params![id_soal, teks, (index + 1) as i64],
            )?;
        }
        Ok(id_soal)
    })
    .await
    .map_err(anyhow::Error::from)
}

pub async fn update(
    db: &Db,
    id_soal: i64,
    jenis: String,
    teks: String,
    opsi_a: String,
    opsi_b: String,
    opsi_c: String,
    opsi_d: String,
    opsi_e: String,
    kunci: String,
    kunci_teks: String,
    poin: f64,
) -> Result<()> {
    db.call(move |conn| {
        conn.execute(
            "UPDATE soal SET jenis=?1,teks_soal=?2,opsi_a=?3,opsi_b=?4,opsi_c=?5,opsi_d=?6,opsi_e=?7,
                    kunci_jawaban=?8,kunci_teks=?9,poin=?10 WHERE id_soal=?11",
            rusqlite::params![jenis,teks,opsi_a,opsi_b,opsi_c,opsi_d,opsi_e,kunci,kunci_teks,poin,id_soal],
        )?;
        Ok(())
    })
    .await
    .map_err(anyhow::Error::from)
}

pub async fn save_form(
    db: &Db,
    id_paket: i64,
    id_soal: Option<i64>,
    jenis: String,
    teks: String,
    opsi_a: String,
    opsi_b: String,
    opsi_c: String,
    opsi_d: String,
    opsi_e: String,
    kunci: String,
    kunci_teks: String,
    poin: f64,
    pilihan: Vec<String>,
) -> Result<i64> {
    db.call(move |conn| {
        let tx = conn.transaction()?;
        let saved_id = if let Some(id) = id_soal {
            tx.execute(
                "UPDATE soal SET jenis=?1,teks_soal=?2,opsi_a=?3,opsi_b=?4,opsi_c=?5,opsi_d=?6,opsi_e=?7,
                        kunci_jawaban=?8,kunci_teks=?9,poin=?10 WHERE id_soal=?11 AND id_paket=?12",
                rusqlite::params![jenis, teks, opsi_a, opsi_b, opsi_c, opsi_d, opsi_e, kunci, kunci_teks, poin, id, id_paket],
            )?;
            if tx.changes() == 0 {
                return Err(rusqlite::Error::QueryReturnedNoRows.into());
            }
            tx.execute("DELETE FROM soal_pilihan WHERE id_soal=?1", rusqlite::params![id])?;
            id
        } else {
            tx.execute(
                "INSERT INTO soal(id_paket,jenis,teks_soal,opsi_a,opsi_b,opsi_c,opsi_d,opsi_e,kunci_jawaban,kunci_teks,poin)
                 VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11)",
                rusqlite::params![id_paket, jenis, teks, opsi_a, opsi_b, opsi_c, opsi_d, opsi_e, kunci, kunci_teks, poin],
            )?;
            tx.last_insert_rowid()
        };

        for (urutan, item) in pilihan.iter().enumerate() {
            tx.execute(
                "INSERT INTO soal_pilihan(id_soal,teks,urutan_benar) VALUES(?1,?2,?3)",
                rusqlite::params![saved_id, item, (urutan + 1) as i64],
            )?;
        }
        if id_soal.is_none() {
            tx.execute(
                "UPDATE paket_ujian SET jumlah_soal = (SELECT COUNT(*) FROM soal WHERE id_paket=?1) WHERE id_paket=?1",
                rusqlite::params![id_paket],
            )?;
        }
        tx.commit()?;
        Ok(saved_id)
    })
    .await
    .map_err(anyhow::Error::from)
}

pub async fn update_gambar(db: &Db, id_soal: i64, gambar: String) -> Result<()> {
    db.call(move |conn| {
        conn.execute("UPDATE soal SET gambar=?1 WHERE id_soal=?2", rusqlite::params![gambar, id_soal])?;
        Ok(())
    })
    .await
    .map_err(anyhow::Error::from)
}

pub async fn delete(db: &Db, id_soal: i64) -> Result<()> {
    db.call(move |conn| {
        conn.execute("DELETE FROM soal WHERE id_soal=?1", rusqlite::params![id_soal])?;
        Ok(())
    })
    .await
    .map_err(anyhow::Error::from)
}

pub async fn count_by_paket(db: &Db, id_paket: i64) -> Result<i64> {
    db.call(move |conn| {
        let n: i64 = conn.query_row(
            "SELECT COUNT(*) FROM soal WHERE id_paket=?1",
            rusqlite::params![id_paket],
            |r| r.get(0),
        )?;
        Ok(n)
    })
    .await
    .map_err(anyhow::Error::from)
}

pub async fn list_pilihan(db: &Db, id_soal: i64) -> Result<Vec<SoalPilihan>> {
    db.call(move |conn| {
        let mut stmt = conn.prepare(
            "SELECT id_pilihan,id_soal,teks,urutan_benar FROM soal_pilihan WHERE id_soal=?1 ORDER BY urutan_benar"
        )?;
        let rows = stmt.query_map(rusqlite::params![id_soal], |row| {
            Ok(SoalPilihan {
                id_pilihan: row.get(0)?,
                id_soal: row.get(1)?,
                teks: row.get(2)?,
                urutan_benar: row.get(3)?,
            })
        })?;
        let mut result = Vec::new();
        for r in rows { result.push(r?); }
        Ok(result)
    })
    .await
    .map_err(anyhow::Error::from)
}

pub async fn list_pilihan_by_paket(db: &Db, id_paket: i64) -> Result<Vec<SoalPilihan>> {
    db.call(move |conn| {
        let mut stmt = conn.prepare(
            "SELECT sp.id_pilihan,sp.id_soal,sp.teks,sp.urutan_benar
             FROM soal_pilihan sp JOIN soal s ON s.id_soal=sp.id_soal
             WHERE s.id_paket=?1 ORDER BY sp.urutan_benar"
        )?;
        let rows = stmt.query_map(rusqlite::params![id_paket], |row| {
            Ok(SoalPilihan {
                id_pilihan: row.get(0)?,
                id_soal: row.get(1)?,
                teks: row.get(2)?,
                urutan_benar: row.get(3)?,
            })
        })?;
        let mut result = Vec::new();
        for r in rows { result.push(r?); }
        Ok(result)
    })
    .await
    .map_err(anyhow::Error::from)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn migration_backfills_legacy_options_without_changing_their_labels() {
        let db = Db::open_in_memory().await.unwrap();
        crate::db::run_migrations(&db).await.unwrap();
        let id_soal = db.call(|conn| {
            conn.execute(
                "INSERT INTO paket_ujian(id_pengawas,judul_ujian,mata_kuliah) VALUES(1,'Ujian','Mapel')",
                [],
            )?;
            let id_paket = conn.last_insert_rowid();
            conn.execute(
                "INSERT INTO soal(id_paket,jenis,teks_soal,opsi_a,opsi_b,opsi_d,kunci_jawaban)
                 VALUES(?1,'pg','Soal lama','A','B','D','D')",
                rusqlite::params![id_paket],
            )?;
            Ok(conn.last_insert_rowid())
        }).await.unwrap();

        crate::db::run_migrations(&db).await.unwrap();
        crate::db::run_migrations(&db).await.unwrap();
        let options = list_pilihan(&db, id_soal).await.unwrap();
        let labels: Vec<String> = options.iter()
            .map(|option| crate::models::soal::label_pilihan(
                option.urutan_benar.saturating_sub(1).max(0) as usize,
            ))
            .collect();

        assert_eq!(labels, ["A", "B", "D"]);
        assert_eq!(options.iter().map(|option| option.teks.as_str()).collect::<Vec<_>>(), ["A", "B", "D"]);
    }
}

