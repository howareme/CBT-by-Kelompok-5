use anyhow::Result;
use crate::models::peserta::PesertaUjian;
use super::Db;

fn map_peserta(row: &rusqlite::Row<'_>) -> rusqlite::Result<PesertaUjian> {
    Ok(PesertaUjian {
        id_peserta: row.get(0)?,
        id_sesi: row.get(1)?,
        nim: row.get(2)?,
        nama: row.get(3)?,
        status_pengerjaan: row.get(4)?,
        status_pelanggaran: row.get(5)?,
        jumlah_pelanggaran: row.get(6)?,
        sisa_waktu: row.get(7)?,
        waktu_mulai: row.get(8)?,
        waktu_terakhir_aktif: row.get(9)?,
        catatan_pengawas: row.get(10)?,
        total_waktu_terpental: row.get(11)?,
    })
}

pub async fn find(db: &Db, id_peserta: i64) -> Result<Option<PesertaUjian>> {
    db.call(move |conn| {
        let mut stmt = conn.prepare(
            "SELECT id_peserta,id_sesi,nim,nama,status_pengerjaan,status_pelanggaran,
                    jumlah_pelanggaran,sisa_waktu,waktu_mulai,waktu_terakhir_aktif,
                    catatan_pengawas,total_waktu_terpental
             FROM peserta_ujian WHERE id_peserta=?1"
        )?;
        let mut rows = stmt.query(rusqlite::params![id_peserta])?;
        Ok(rows.next()?.map(|r| map_peserta(r).unwrap()))
    })
    .await
    .map_err(anyhow::Error::from)
}

pub async fn find_by_nim_sesi(db: &Db, nim: String, id_sesi: i64) -> Result<Option<PesertaUjian>> {
    db.call(move |conn| {
        let mut stmt = conn.prepare(
            "SELECT id_peserta,id_sesi,nim,nama,status_pengerjaan,status_pelanggaran,
                    jumlah_pelanggaran,sisa_waktu,waktu_mulai,waktu_terakhir_aktif,
                    catatan_pengawas,total_waktu_terpental
             FROM peserta_ujian WHERE nim=?1 AND id_sesi=?2"
        )?;
        let mut rows = stmt.query(rusqlite::params![nim, id_sesi])?;
        Ok(rows.next()?.map(|r| map_peserta(r).unwrap()))
    })
    .await
    .map_err(anyhow::Error::from)
}

pub async fn insert(db: &Db, id_sesi: i64, nim: String, nama: String) -> Result<i64> {
    db.call(move |conn| {
        conn.execute(
            "INSERT INTO peserta_ujian(id_sesi,nim,nama) VALUES(?1,?2,?3)",
            rusqlite::params![id_sesi, nim, nama],
        )?;
        Ok(conn.last_insert_rowid())
    })
    .await
    .map_err(anyhow::Error::from)
}

pub async fn list_by_sesi(db: &Db, id_sesi: i64) -> Result<Vec<PesertaUjian>> {
    db.call(move |conn| {
        let mut stmt = conn.prepare(
            "SELECT id_peserta,id_sesi,nim,nama,status_pengerjaan,status_pelanggaran,
                    jumlah_pelanggaran,sisa_waktu,waktu_mulai,waktu_terakhir_aktif,
                    catatan_pengawas,total_waktu_terpental
             FROM peserta_ujian WHERE id_sesi=?1 ORDER BY nama"
        )?;
        let rows = stmt.query_map(rusqlite::params![id_sesi], map_peserta)?;
        let mut result = Vec::new();
        for r in rows { result.push(r?); }
        Ok(result)
    })
    .await
    .map_err(anyhow::Error::from)
}

pub async fn mulai(db: &Db, id_peserta: i64, sisa_waktu: i64) -> Result<()> {
    db.call(move |conn| {
        conn.execute(
            "UPDATE peserta_ujian SET status_pengerjaan='berlangsung',
                    waktu_mulai=datetime('now','localtime'),
                    waktu_terakhir_aktif=datetime('now','localtime'),
                    sisa_waktu=?1 WHERE id_peserta=?2",
            rusqlite::params![sisa_waktu, id_peserta],
        )?;
        Ok(())
    })
    .await
    .map_err(anyhow::Error::from)
}

pub async fn resume(db: &Db, id_peserta: i64) -> Result<()> {
    db.call(move |conn| {
        conn.execute(
            "UPDATE peserta_ujian SET status_pengerjaan='berlangsung',
                    waktu_mulai=datetime('now','localtime'),
                    waktu_terakhir_aktif=datetime('now','localtime')
             WHERE id_peserta=?1",
            rusqlite::params![id_peserta],
        )?;
        Ok(())
    })
    .await
    .map_err(anyhow::Error::from)
}

pub async fn selesai(db: &Db, id_peserta: i64) -> Result<()> {
    db.call(move |conn| {
        conn.execute(
            "UPDATE peserta_ujian SET status_pengerjaan='selesai',
                    waktu_terakhir_aktif=datetime('now','localtime') WHERE id_peserta=?1",
            rusqlite::params![id_peserta],
        )?;
        Ok(())
    })
    .await
    .map_err(anyhow::Error::from)
}

pub async fn terpental(db: &Db, id_peserta: i64, sisa: i64) -> Result<()> {
    db.call(move |conn| {
        conn.execute(
            "UPDATE peserta_ujian SET status_pengerjaan='terpental',
                    status_pelanggaran='kuning',
                    jumlah_pelanggaran=jumlah_pelanggaran+1,
                    sisa_waktu=?1,
                    waktu_terakhir_aktif=datetime('now','localtime')
             WHERE id_peserta=?2",
            rusqlite::params![sisa, id_peserta],
        )?;
        Ok(())
    })
    .await
    .map_err(anyhow::Error::from)
}

pub async fn update_terakhir_aktif(db: &Db, id_peserta: i64) -> Result<()> {
    db.call(move |conn| {
        conn.execute(
            "UPDATE peserta_ujian SET waktu_terakhir_aktif=datetime('now','localtime') WHERE id_peserta=?1",
            rusqlite::params![id_peserta],
        )?;
        Ok(())
    })
    .await
    .map_err(anyhow::Error::from)
}

pub async fn beri_peringatan(
    db: &Db,
    id_peserta: i64,
    id_sesi: i64,
    level: String,
    catatan: Option<String>,
) -> Result<()> {
    db.call(move |conn| {
        conn.execute(
            "UPDATE peserta_ujian SET status_pelanggaran=?1,catatan_pengawas=?2,
                    jumlah_pelanggaran=jumlah_pelanggaran+CASE WHEN ?1='hijau' THEN 0 ELSE 1 END
             WHERE id_peserta=?3 AND id_sesi=?4",
            rusqlite::params![level, catatan, id_peserta, id_sesi],
        )?;
        Ok(())
    })
    .await
    .map_err(anyhow::Error::from)
}

pub async fn list_belum_selesai(db: &Db, id_sesi: i64) -> Result<Vec<i64>> {
    db.call(move |conn| {
        let mut stmt = conn.prepare(
            "SELECT id_peserta FROM peserta_ujian WHERE id_sesi=?1 AND status_pengerjaan NOT IN ('selesai')"
        )?;
        let rows = stmt.query_map(rusqlite::params![id_sesi], |r| r.get(0))?;
        let mut result = Vec::new();
        for r in rows { result.push(r?); }
        Ok(result)
    })
    .await
    .map_err(anyhow::Error::from)
}

pub async fn delete_by_sesi(db: &Db, id_sesi: i64) -> Result<()> {
    db.call(move |conn| {
        conn.execute(
            "DELETE FROM peserta_ujian WHERE id_sesi=?1",
            rusqlite::params![id_sesi],
        )?;
        Ok(())
    })
    .await
    .map_err(anyhow::Error::from)
}

// Jawaban peserta
pub async fn simpan_jawaban(
    db: &Db,
    id_peserta: i64,
    id_soal: i64,
    jawaban: String,
    adalah_benar: i64,
    skor: Option<i64>,
) -> Result<()> {
    db.call(move |conn| {
        conn.execute(
            "INSERT INTO jawaban_peserta(id_peserta,id_soal,jawaban,adalah_benar,skor_persen)
             VALUES(?1,?2,?3,?4,?5)
             ON CONFLICT(id_peserta,id_soal) DO UPDATE SET
             jawaban=excluded.jawaban,adalah_benar=excluded.adalah_benar,skor_persen=excluded.skor_persen,
             ai_skor=NULL,ai_feedback=NULL,ai_status=NULL,ai_error=NULL",
            rusqlite::params![id_peserta, id_soal, jawaban, adalah_benar, skor],
        )?;
        Ok(())
    })
    .await
    .map_err(anyhow::Error::from)
}

pub async fn get_jawaban_map(db: &Db, id_peserta: i64) -> Result<std::collections::HashMap<i64, String>> {
    db.call(move |conn| {
        let mut stmt = conn.prepare(
            "SELECT id_soal, jawaban FROM jawaban_peserta
             WHERE id_peserta=?1 AND jawaban IS NOT NULL AND jawaban != ''"
        )?;
        let rows = stmt.query_map(rusqlite::params![id_peserta], |r| {
            Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?))
        })?;
        let mut map = std::collections::HashMap::new();
        for r in rows {
            let (id, jw) = r?;
            map.insert(id, jw);
        }
        Ok(map)
    })
    .await
    .map_err(anyhow::Error::from)
}

pub async fn count_jawaban(db: &Db, id_peserta: i64) -> Result<i64> {
    db.call(move |conn| {
        let n: i64 = conn.query_row(
            "SELECT COUNT(*) FROM jawaban_peserta WHERE id_peserta=?1 AND jawaban IS NOT NULL AND jawaban != ''",
            rusqlite::params![id_peserta],
            |r| r.get(0),
        )?;
        Ok(n)
    })
    .await
    .map_err(anyhow::Error::from)
}

pub async fn log_pelanggaran(db: &Db, id_peserta: i64, jenis: String) -> Result<()> {
    db.call(move |conn| {
        conn.execute(
            "INSERT INTO log_pelanggaran(id_peserta,jenis) VALUES(?1,?2)",
            rusqlite::params![id_peserta, jenis],
        )?;
        Ok(())
    })
    .await
    .map_err(anyhow::Error::from)
}

pub async fn log_pelanggaran_manual(
    db: &Db,
    id_peserta: i64,
    tindakan: String,
    catatan: Option<String>,
) -> Result<()> {
    db.call(move |conn| {
        conn.execute(
            "INSERT INTO log_pelanggaran(id_peserta,jenis,tindakan,catatan_pengawas) VALUES(?1,'manual',?2,?3)",
            rusqlite::params![id_peserta, tindakan, catatan],
        )?;
        Ok(())
    })
    .await
    .map_err(anyhow::Error::from)
}

pub async fn notif_insert(db: &Db, id_sesi: i64, id_peserta: i64, pesan: String) -> Result<()> {
    db.call(move |conn| {
        conn.execute(
            "INSERT INTO notifikasi(id_sesi,id_peserta,pesan) VALUES(?1,?2,?3)",
            rusqlite::params![id_sesi, id_peserta, pesan],
        )?;
        Ok(())
    })
    .await
    .map_err(anyhow::Error::from)
}

pub async fn notif_list_unread(db: &Db, id_sesi: i64) -> Result<Vec<(i64, String)>> {
    db.call(move |conn| {
        let mut stmt = conn.prepare(
            "SELECT id_notif,pesan FROM notifikasi WHERE id_sesi=?1 AND sudah_dibaca=0 ORDER BY created_at"
        )?;
        let rows = stmt.query_map(rusqlite::params![id_sesi], |r| {
            Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?))
        })?;
        let mut result = Vec::new();
        for r in rows { result.push(r?); }
        Ok(result)
    })
    .await
    .map_err(anyhow::Error::from)
}

pub async fn notif_baca(db: &Db, id_notif: i64) -> Result<()> {
    db.call(move |conn| {
        conn.execute("UPDATE notifikasi SET sudah_dibaca=1 WHERE id_notif=?1", rusqlite::params![id_notif])?;
        Ok(())
    })
    .await
    .map_err(anyhow::Error::from)
}
