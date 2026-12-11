#![allow(dead_code)]
pub mod pengawas;
pub mod paket;
pub mod soal;
pub mod sesi;
pub mod peserta;
pub mod hasil;

use anyhow::Result;
use tokio_rusqlite::Connection;

pub type Db = Connection;

pub async fn run_migrations(db: &Db) -> Result<()> {
    let sql = include_str!("../../migrations/001_init.sql");
    db.call(move |conn| {
        conn.execute_batch(sql)?;
        let columns = {
            let mut statement = conn.prepare("PRAGMA table_info(jawaban_peserta)")?;
            let rows = statement.query_map([], |row| row.get::<_, String>(1))?;
            rows.collect::<rusqlite::Result<Vec<_>>>()?
        };
        for (name, definition) in [
            ("ai_skor", "INTEGER"),
            ("ai_feedback", "TEXT"),
            ("ai_status", "TEXT"),
            ("ai_error", "TEXT"),
        ] {
            if !columns.iter().any(|column| column == name) {
                conn.execute_batch(&format!(
                    "ALTER TABLE jawaban_peserta ADD COLUMN {name} {definition}"
                ))?;
            }
        }
        conn.execute_batch(
            "UPDATE jawaban_peserta
             SET skor_persen=NULL,adalah_benar=0
             WHERE id_soal IN (SELECT id_soal FROM soal WHERE jenis='isian')
               AND skor_persen IS NOT NULL AND catatan IS NULL
               AND COALESCE(TRIM(jawaban),'')!=''",
        )?;
        Ok(())
    })
    .await
    .map_err(anyhow::Error::from)?;
    Ok(())
}

/// Generate a unique 8-char uppercase exam code
pub async fn generate_kode(db: &Db) -> Result<String> {
    use rand::Rng;
    const CHARS: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";
    loop {
        let kode: String = {
            let mut rng = rand::thread_rng();
            (0..8)
                .map(|_| CHARS[rng.gen_range(0..CHARS.len())] as char)
                .collect()
        };
        let kode2 = kode.clone();
        let exists: bool = db
            .call(move |conn| {
                let count: i64 = conn.query_row(
                    "SELECT COUNT(*) FROM sesi_ujian WHERE kode_ujian=?1",
                    rusqlite::params![kode2],
                    |r| r.get(0),
                )?;
                Ok(count > 0)
            })
            .await
            .map_err(anyhow::Error::from)?;
        if !exists {
            return Ok(kode);
        }
    }
}

/// Sync jumlah_soal in paket_ujian
pub async fn sync_jumlah_soal(db: &Db, id_paket: i64) -> Result<()> {
    db.call(move |conn| {
        conn.execute(
            "UPDATE paket_ujian SET jumlah_soal = (SELECT COUNT(*) FROM soal WHERE id_paket=?1) WHERE id_paket=?1",
            rusqlite::params![id_paket],
        )?;
        Ok(())
    })
    .await
    .map_err(anyhow::Error::from)?;
    Ok(())
}

/// Format seconds as "X menit YY detik"
pub fn format_durasi(detik: i64) -> String {
    let m = detik / 60;
    let s = detik % 60;
    format!("{} menit {:02} detik", m, s)
}

/// Deteksi IP LAN aktif laptop (bukan loopback, bukan VMware, bukan APIPA)
pub fn lan_ip() -> String {
    #[cfg(target_os = "windows")]
    {
        if let Ok(out) = std::process::Command::new("ipconfig").output() {
            let txt = String::from_utf8_lossy(&out.stdout);
            let skip = ["192.168.85.", "192.168.239.", "169.254.", "127."];
            for line in txt.lines() {
                if let Some(pos) = line.find("IPv4") {
                    if let Some(colon) = line[pos..].rfind(':') {
                        let ip = line[pos + colon + 1..].trim();
                        if !skip.iter().any(|s| ip.starts_with(s)) {
                            if ip.starts_with("192.168.") || ip.starts_with("10.") || ip.starts_with("172.") {
                                return ip.to_string();
                            }
                        }
                    }
                }
            }
        }
    }
    #[cfg(not(target_os = "windows"))]
    {
        if let Ok(out) = std::process::Command::new("hostname").arg("-I").output() {
            let txt = String::from_utf8_lossy(&out.stdout);
            for ip in txt.split_whitespace() {
                if ip.starts_with("192.168.") || ip.starts_with("10.") {
                    return ip.to_string();
                }
            }
        }
    }
    "localhost".to_string()
}

/// URL login peserta dengan IP LAN
pub fn url_peserta(kode: &str) -> String {
    format!("http://{}:8080/peserta/login?kode={}", lan_ip(), kode)
}

/// Escape HTML special chars
pub fn e(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#x27;")
}

#[cfg(test)]
mod tests {
    use super::{run_migrations, Db};

    #[tokio::test]
    async fn migration_adds_ai_review_columns_to_existing_answers() {
        let db = Db::open_in_memory().await.unwrap();
        db.call(|conn| {
            conn.execute_batch(
                r#"CREATE TABLE soal (
                    id_soal INTEGER PRIMARY KEY,
                    id_paket INTEGER NOT NULL,
                    jenis TEXT NOT NULL,
                    teks_soal TEXT NOT NULL,
                    gambar TEXT,
                    opsi_a TEXT,
                    opsi_b TEXT,
                    opsi_c TEXT,
                    opsi_d TEXT,
                    opsi_e TEXT,
                    kunci_jawaban TEXT,
                    kunci_teks TEXT,
                    poin REAL NOT NULL DEFAULT 1.0,
                    urutan INTEGER NOT NULL DEFAULT 0
                );
                CREATE TABLE jawaban_peserta (
                    id_jawaban INTEGER PRIMARY KEY,
                    id_peserta INTEGER NOT NULL,
                    id_soal INTEGER NOT NULL,
                    jawaban TEXT,
                    adalah_benar INTEGER,
                    skor_persen INTEGER,
                    catatan TEXT
                );
                INSERT INTO soal(id_soal,id_paket,jenis,teks_soal,kunci_teks)
                VALUES(1,1,'isian','Ibu kota Indonesia?','Jakarta');
                INSERT INTO jawaban_peserta(id_jawaban,id_peserta,id_soal,jawaban,adalah_benar,skor_persen)
                VALUES(1,1,1,'Jakarta',1,100);"#,
            )?;
            Ok(())
        })
        .await
        .unwrap();

        run_migrations(&db).await.unwrap();
        let columns = db
            .call(|conn| {
                let mut statement = conn.prepare("PRAGMA table_info(jawaban_peserta)")?;
                let rows = statement.query_map([], |row| row.get::<_, String>(1))?;
                Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
            })
            .await
            .unwrap();

        for column in ["ai_skor", "ai_feedback", "ai_status", "ai_error"] {
            assert!(columns.iter().any(|existing| existing == column));
        }
        let legacy_score: Option<i64> = db
            .call(|conn| {
                Ok(conn.query_row(
                    "SELECT skor_persen FROM jawaban_peserta WHERE id_jawaban=1",
                    [],
                    |row| row.get(0),
                )?)
            })
            .await
            .unwrap();
        assert_eq!(legacy_score, None);
    }
}
