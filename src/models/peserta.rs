use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PesertaUjian {
    pub id_peserta: i64,
    pub id_sesi: i64,
    pub nim: String,
    pub nama: String,
    pub status_pengerjaan: String,
    pub status_pelanggaran: String,
    pub jumlah_pelanggaran: i64,
    pub sisa_waktu: i64,
    pub waktu_mulai: Option<String>,
    pub waktu_terakhir_aktif: Option<String>,
    pub catatan_pengawas: Option<String>,
    pub total_waktu_terpental: i64,
}
