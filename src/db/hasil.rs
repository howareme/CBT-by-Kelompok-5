use anyhow::Result;
use crate::models::hasil::HasilUjian;
use super::Db;

pub async fn upsert(
    db: &Db,
    id_peserta: i64,
    id_sesi: i64,
    jumlah_benar: i64,
    total_soal: i64,
    poin_diperoleh: f64,
    total_poin: f64,
    nilai: f64,
    menunggu: i64,
    durasi: i64,
    jumlah_pelanggaran: i64,
    status_akhir: String,
) -> Result<()> {
    db.call(move |conn| {
        conn.execute(
            "INSERT INTO hasil_ujian(id_peserta,id_sesi,jumlah_benar,total_soal,poin_diperoleh,
                    total_poin,nilai,menunggu_penilaian,durasi_pengerjaan,jumlah_pelanggaran,status_akhir)
             VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11)
             ON CONFLICT(id_peserta) DO UPDATE SET
             jumlah_benar=excluded.jumlah_benar,total_soal=excluded.total_soal,
             poin_diperoleh=excluded.poin_diperoleh,total_poin=excluded.total_poin,
             nilai=excluded.nilai,menunggu_penilaian=excluded.menunggu_penilaian,
             durasi_pengerjaan=excluded.durasi_pengerjaan,
             jumlah_pelanggaran=excluded.jumlah_pelanggaran,
             status_akhir=excluded.status_akhir",
            rusqlite::params![
                id_peserta, id_sesi, jumlah_benar, total_soal, poin_diperoleh,
                total_poin, nilai, menunggu, durasi, jumlah_pelanggaran, status_akhir
            ],
        )?;
        Ok(())
    })
    .await
    .map_err(anyhow::Error::from)
}

pub async fn find_by_peserta(db: &Db, id_peserta: i64) -> Result<Option<HasilUjian>> {
    db.call(move |conn| {
        let mut stmt = conn.prepare(
            "SELECT id_hasil,id_peserta,id_sesi,jumlah_benar,total_soal,poin_diperoleh,total_poin,
                    nilai,menunggu_penilaian,durasi_pengerjaan,jumlah_pelanggaran,status_akhir,created_at
             FROM hasil_ujian WHERE id_peserta=?1"
        )?;
        let mut rows = stmt.query(rusqlite::params![id_peserta])?;
        if let Some(row) = rows.next()? {
            Ok(Some(HasilUjian {
                id_hasil: row.get(0)?,
                id_peserta: row.get(1)?,
                id_sesi: row.get(2)?,
                jumlah_benar: row.get(3)?,
                total_soal: row.get(4)?,
                poin_diperoleh: row.get(5)?,
                total_poin: row.get(6)?,
                nilai: row.get(7)?,
                menunggu_penilaian: row.get(8)?,
                durasi_pengerjaan: row.get(9)?,
                jumlah_pelanggaran: row.get(10)?,
                status_akhir: row.get(11)?,
                created_at: row.get(12)?,
            }))
        } else {
            Ok(None)
        }
    })
    .await
    .map_err(anyhow::Error::from)
}

pub async fn list_by_sesi(db: &Db, id_sesi: i64) -> Result<Vec<serde_json::Value>> {
    db.call(move |conn| {
        let mut stmt = conn.prepare(
            "SELECT pu.nim,pu.nama,h.jumlah_benar,h.total_soal,h.poin_diperoleh,h.total_poin,
                    h.nilai,h.menunggu_penilaian,
                    CASE WHEN h.durasi_pengerjaan > 0 THEN h.durasi_pengerjaan
                         WHEN pu.waktu_mulai IS NOT NULL THEN MIN(
                             MAX(COALESCE(CAST(strftime('%s',h.created_at,'utc') AS INTEGER) -
                                          CAST(strftime('%s',pu.waktu_mulai,'utc') AS INTEGER),0),0),
                             COALESCE((SELECT p.durasi * 60 FROM sesi_ujian s
                                       JOIN paket_ujian p ON p.id_paket=s.id_paket
                                       WHERE s.id_sesi=h.id_sesi),0))
                         ELSE h.durasi_pengerjaan END,
                    h.jumlah_pelanggaran,
                    h.status_akhir,pu.catatan_pengawas
             FROM hasil_ujian h JOIN peserta_ujian pu ON pu.id_peserta=h.id_peserta
             WHERE h.id_sesi=?1 ORDER BY h.nilai DESC"
        )?;
        let rows = stmt.query_map(rusqlite::params![id_sesi], |row| {
            Ok(serde_json::json!({
                "nim": row.get::<_,String>(0)?,
                "nama": row.get::<_,String>(1)?,
                "jumlah_benar": row.get::<_,i64>(2)?,
                "total_soal": row.get::<_,i64>(3)?,
                "poin_diperoleh": row.get::<_,f64>(4)?,
                "total_poin": row.get::<_,f64>(5)?,
                "nilai": row.get::<_,f64>(6)?,
                "menunggu_penilaian": row.get::<_,i64>(7)?,
                "durasi_pengerjaan": row.get::<_,i64>(8)?,
                "jumlah_pelanggaran": row.get::<_,i64>(9)?,
                "status_akhir": row.get::<_,String>(10)?,
                "catatan_pengawas": row.get::<_,Option<String>>(11)?
            }))
        })?;
        let mut result = Vec::new();
        for r in rows { result.push(r?); }
        Ok(result)
    })
    .await
    .map_err(anyhow::Error::from)
}
