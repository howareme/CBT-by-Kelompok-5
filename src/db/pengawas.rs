use anyhow::Result;
use crate::models::pengawas::Pengawas;
use super::Db;

pub async fn find_by_username(db: &Db, username: String) -> Result<Option<Pengawas>> {
    db.call(move |conn| {
        let mut stmt = conn.prepare(
            "SELECT id_pengawas,nama,username,password,kode_reset,created_at FROM pengawas WHERE username=?1"
        )?;
        let mut rows = stmt.query(rusqlite::params![username])?;
        if let Some(row) = rows.next()? {
            Ok(Some(Pengawas {
                id_pengawas: row.get(0)?,
                nama: row.get(1)?,
                username: row.get(2)?,
                password: row.get(3)?,
                kode_reset: row.get(4)?,
                created_at: row.get(5)?,
            }))
        } else {
            Ok(None)
        }
    })
    .await
    .map_err(anyhow::Error::from)
}

pub async fn find_by_id(db: &Db, id: i64) -> Result<Option<Pengawas>> {
    db.call(move |conn| {
        let mut stmt = conn.prepare(
            "SELECT id_pengawas,nama,username,password,kode_reset,created_at FROM pengawas WHERE id_pengawas=?1"
        )?;
        let mut rows = stmt.query(rusqlite::params![id])?;
        if let Some(row) = rows.next()? {
            Ok(Some(Pengawas {
                id_pengawas: row.get(0)?,
                nama: row.get(1)?,
                username: row.get(2)?,
                password: row.get(3)?,
                kode_reset: row.get(4)?,
                created_at: row.get(5)?,
            }))
        } else {
            Ok(None)
        }
    })
    .await
    .map_err(anyhow::Error::from)
}

pub async fn update_password(db: &Db, id: i64, hash: String) -> Result<()> {
    db.call(move |conn| {
        conn.execute("UPDATE pengawas SET password=?1 WHERE id_pengawas=?2", rusqlite::params![hash, id])?;
        Ok(())
    })
    .await
    .map_err(anyhow::Error::from)
}

pub async fn update_kode_reset(db: &Db, id: i64, kode: Option<String>) -> Result<()> {
    db.call(move |conn| {
        conn.execute("UPDATE pengawas SET kode_reset=?1 WHERE id_pengawas=?2", rusqlite::params![kode, id])?;
        Ok(())
    })
    .await
    .map_err(anyhow::Error::from)
}
