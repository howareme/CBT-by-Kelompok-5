/// Business logic: scoring, finalization, violation recording
use anyhow::Result;
use crate::db::{self, Db};
use crate::models::peserta::PesertaUjian;
use crate::models::soal::Soal;

/// Score and persist a single answer
pub async fn simpan_jawaban(db: &Db, id_peserta: i64, soal: &Soal, jawaban: String) -> Result<()> {
    let (adalah_benar, skor): (i64, Option<i64>) = match soal.jenis.as_str() {
        "isian" => (0, None), // AI suggestion and supervisor approval
        "uraian" => (0, None), // always manual
        "pgk" => {
            let kunci_raw = soal.kunci_teks.as_deref().unwrap_or("");
            let kunci: Vec<&str> = kunci_raw.split(',').map(|s| s.trim()).filter(|s| !s.is_empty()).collect();
            let pilih: Vec<&str> = jawaban.split(',').map(|s| s.trim()).filter(|s| !s.is_empty()).collect();
            let benar_p = pilih.iter().filter(|p| kunci.contains(p)).count() as i64;
            let salah_p = pilih.len() as i64 - benar_p;
            let skor_val = if !kunci.is_empty() {
                ((benar_p - salah_p).max(0) * 100 / kunci.len() as i64).max(0).min(100)
            } else { 0 };
            (if skor_val == 100 { 1 } else { 0 }, Some(skor_val))
        }
        "bs" => {
            let kunci = soal.kunci_jawaban.as_deref().unwrap_or("").to_uppercase();
            let benar = jawaban.to_uppercase() == kunci;
            (if benar { 1 } else { 0 }, Some(if benar { 100 } else { 0 }))
        }
        "pg" => {
            let kunci = soal.kunci_jawaban.as_deref().unwrap_or("").to_uppercase();
            let benar = jawaban.to_uppercase() == kunci;
            (if benar { 1 } else { 0 }, Some(if benar { 100 } else { 0 }))
        }
        _ => return Err(anyhow::anyhow!("jenis soal tidak didukung")),
    };

    db::peserta::simpan_jawaban(db, id_peserta, soal.id_soal, jawaban, adalah_benar, skor).await
}

/// Finalize exam: compute score, insert hasil_ujian, mark peserta as selesai
pub async fn finalisasi_ujian(db: &Db, id_peserta: i64) -> Result<serde_json::Value> {
    let p = db::peserta::find(db, id_peserta).await?;
    let p = match p {
        Some(x) => x,
        None => return Err(anyhow::anyhow!("peserta tidak ditemukan")),
    };
    if p.status_pengerjaan == "selesai" {
        // Already done — just return ok
        return Ok(serde_json::json!({"ok": true}));
    }

    let sesi = db::sesi::find_with_paket(db, p.id_sesi).await?;
    let sesi = match sesi {
        Some(x) => x,
        None => return Err(anyhow::anyhow!("sesi tidak ditemukan")),
    };

    // Count answers
    let benar: i64 = db.call({
        let id = id_peserta;
        move |conn| {
            let n: i64 = conn.query_row(
                "SELECT COUNT(*) FROM jawaban_peserta WHERE id_peserta=?1 AND adalah_benar=1",
                rusqlite::params![id], |r| r.get(0)
            )?;
            Ok(n)
        }
    }).await?;

    let total: i64 = db.call({
        let ip = sesi.id_paket;
        move |conn| {
            let n: i64 = conn.query_row(
                "SELECT COUNT(*) FROM soal WHERE id_paket=?1",
                rusqlite::params![ip], |r| r.get(0)
            )?;
            Ok(n)
        }
    }).await?;

    let poin_benar: f64 = db.call({
        let id = id_peserta;
        move |conn| {
            let n: f64 = conn.query_row(
                "SELECT COALESCE(SUM(s.poin * COALESCE(j.skor_persen,0) / 100.0),0)
                 FROM jawaban_peserta j JOIN soal s ON s.id_soal=j.id_soal WHERE j.id_peserta=?1",
                rusqlite::params![id], |r| r.get(0)
            )?;
            Ok(n)
        }
    }).await?;

    let poin_total: f64 = db.call({
        let ip = sesi.id_paket;
        move |conn| {
            let n: f64 = conn.query_row(
                "SELECT COALESCE(SUM(poin),0) FROM soal WHERE id_paket=?1",
                rusqlite::params![ip], |r| r.get(0)
            )?;
            Ok(n)
        }
    }).await?;

    let nilai = if poin_total > 0.0 { (poin_benar / poin_total * 100.0 * 100.0).round() / 100.0 } else { 0.0 };

    let menunggu: i64 = db.call({
        let id = id_peserta;
        move |conn| {
            let n: i64 = conn.query_row(
                "SELECT COUNT(*) FROM jawaban_peserta j JOIN soal s ON s.id_soal=j.id_soal
                 WHERE j.id_peserta=?1 AND s.jenis IN ('isian','uraian') AND j.skor_persen IS NULL AND j.jawaban != ''",
                rusqlite::params![id], |r| r.get(0)
            )?;
            Ok(n)
        }
    }).await?;

    let batas_durasi = sesi.durasi * 60;
    let fallback_durasi = if p.waktu_mulai.is_some() {
        (batas_durasi - p.sisa_waktu.max(0)).max(0)
    } else {
        0
    };
    let durasi_berjalan: i64 = db.call({
        let id = id_peserta;
        move |conn| {
            let durasi: i64 = conn.query_row(
                "SELECT CASE WHEN waktu_mulai IS NULL THEN ?2
                     ELSE CAST(strftime('%s','now') AS INTEGER) -
                          CAST(strftime('%s',waktu_mulai,'utc') AS INTEGER)
                 END
                 FROM peserta_ujian WHERE id_peserta=?1",
                rusqlite::params![id, fallback_durasi],
                |row| row.get(0),
            )?;
            Ok(durasi)
        }
    }).await?;
    let durasi_efektif = durasi_berjalan.clamp(0, batas_durasi);

    db::peserta::selesai(db, id_peserta).await?;
    db::hasil::upsert(
        db, id_peserta, p.id_sesi,
        benar, total, poin_benar, poin_total, nilai,
        if menunggu > 0 { 1 } else { 0 },
        durasi_efektif, p.jumlah_pelanggaran,
        p.status_pelanggaran.clone(),
    ).await?;

    Ok(serde_json::json!({
        "benar": benar, "total": total, "nilai": nilai,
        "poin_diperoleh": poin_benar, "total_poin": poin_total,
        "durasi": durasi_efektif,
        "tampilkan_kunci": sesi.tampilkan_kunci,
    }))
}

/// Record a violation (tab switch / close) and eject the student
pub async fn catat_pelanggaran(db: &Db, p: &PesertaUjian, jenis: &str) -> Result<()> {
    // Compute sisa waktu
    let sisa = p.sisa_waktu.max(0);

    db::peserta::terpental(db, p.id_peserta, sisa).await?;
    db::peserta::log_pelanggaran(db, p.id_peserta, jenis.to_string()).await?;

    let pesan = format!("{} ({}) terdeteksi: {}", p.nama, p.nim, jenis);
    db::peserta::notif_insert(db, p.id_sesi, p.id_peserta, pesan).await?;

    Ok(())
}

/// Hitung ulang hasil ujian setelah skor isian/uraian diubah manual
pub async fn hitung_ulang_hasil(db: &Db, id_peserta: i64) -> Result<()> {
    let p = match db::peserta::find(db, id_peserta).await? {
        Some(x) => x,
        None => return Ok(()),
    };
    if p.status_pengerjaan != "selesai" { return Ok(()); }

    let sesi = match db::sesi::find_with_paket(db, p.id_sesi).await? {
        Some(x) => x,
        None => return Ok(()),
    };
    let id_paket = sesi.id_paket;

    let benar: i64 = db.call({
        let id = id_peserta;
        move |conn| Ok(conn.query_row(
            "SELECT COUNT(*) FROM jawaban_peserta WHERE id_peserta=?1 AND adalah_benar=1",
            rusqlite::params![id], |r| r.get(0)).unwrap_or(0))
    }).await?;

    let total: i64 = db.call(move |conn| Ok(conn.query_row(
        "SELECT COUNT(*) FROM soal WHERE id_paket=?1",
        rusqlite::params![id_paket], |r| r.get(0)).unwrap_or(0)
    )).await?;

    let poin_benar: f64 = db.call({
        let id = id_peserta;
        move |conn| Ok(conn.query_row(
            "SELECT COALESCE(SUM(s.poin * COALESCE(j.skor_persen,0)/100.0),0)
             FROM jawaban_peserta j JOIN soal s ON s.id_soal=j.id_soal WHERE j.id_peserta=?1",
            rusqlite::params![id], |r| r.get(0)).unwrap_or(0.0))
    }).await?;

    let poin_total: f64 = db.call(move |conn| Ok(conn.query_row(
        "SELECT COALESCE(SUM(poin),0) FROM soal WHERE id_paket=?1",
        rusqlite::params![id_paket], |r| r.get(0)).unwrap_or(0.0)
    )).await?;

    let nilai = if poin_total > 0.0 { (poin_benar / poin_total * 100.0 * 100.0).round() / 100.0 } else { 0.0 };

    let menunggu: i64 = db.call({
        let id = id_peserta;
        move |conn| Ok(conn.query_row(
            "SELECT COUNT(*) FROM jawaban_peserta j JOIN soal s ON s.id_soal=j.id_soal
             WHERE j.id_peserta=?1 AND s.jenis IN ('isian','uraian') AND j.skor_persen IS NULL",
            rusqlite::params![id], |r| r.get(0)).unwrap_or(0))
    }).await?;

    db.call({
        let id = id_peserta;
        move |conn| {
            conn.execute(
                "UPDATE hasil_ujian SET jumlah_benar=?1, total_soal=?2, poin_diperoleh=?3,
                 total_poin=?4, nilai=?5, menunggu_penilaian=?6 WHERE id_peserta=?7",
                rusqlite::params![benar, total, poin_benar, poin_total, nilai,
                    if menunggu > 0 {1} else {0}, id],
            )?;
            Ok(())
        }
    }).await?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::simpan_jawaban;
    use crate::{db, db::Db, models::soal::Soal};

    #[tokio::test]
    async fn isian_answers_wait_for_ai_or_supervisor_review() {
        let db = Db::open_in_memory().await.unwrap();
        db::run_migrations(&db).await.unwrap();
        let (id_peserta, id_soal) = db
            .call(|conn| {
                conn.execute(
                    "INSERT INTO paket_ujian(id_pengawas,judul_ujian,mata_kuliah)
                     VALUES(1,'Uji AI','Uji')",
                    [],
                )?;
                let id_paket = conn.last_insert_rowid();
                conn.execute(
                    "INSERT INTO sesi_ujian(id_paket,id_pengawas,kode_ujian)
                     VALUES(?1,1,'AIUJIAN1')",
                    rusqlite::params![id_paket],
                )?;
                let id_sesi = conn.last_insert_rowid();
                conn.execute(
                    "INSERT INTO peserta_ujian(id_sesi,nim,nama) VALUES(?1,'TEST01','Peserta Uji')",
                    rusqlite::params![id_sesi],
                )?;
                let id_peserta = conn.last_insert_rowid();
                conn.execute(
                    "INSERT INTO soal(id_paket,jenis,teks_soal,kunci_teks)
                     VALUES(?1,'isian','Ibu kota Indonesia?','Jakarta')",
                    rusqlite::params![id_paket],
                )?;
                Ok((id_peserta, conn.last_insert_rowid()))
            })
            .await
            .unwrap();
        let soal: Soal = db::soal::find(&db, id_soal).await.unwrap().unwrap();

        simpan_jawaban(&db, id_peserta, &soal, "Jakarta".to_string())
            .await
            .unwrap();
        let skor: Option<i64> = db
            .call(move |conn| {
                Ok(conn.query_row(
                    "SELECT skor_persen FROM jawaban_peserta WHERE id_peserta=?1 AND id_soal=?2",
                    rusqlite::params![id_peserta, id_soal],
                    |row| row.get(0),
                )?)
            })
            .await
            .unwrap();

        assert_eq!(skor, None);
    }
}
