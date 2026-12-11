use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HasilUjian {
    pub id_hasil: i64,
    pub id_peserta: i64,
    pub id_sesi: i64,
    pub jumlah_benar: i64,
    pub total_soal: i64,
    pub poin_diperoleh: f64,
    pub total_poin: f64,
    pub nilai: f64,
    pub menunggu_penilaian: i64,
    pub durasi_pengerjaan: i64,
    pub jumlah_pelanggaran: i64,
    pub status_akhir: String,
    pub created_at: String,
}
