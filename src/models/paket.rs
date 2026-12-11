use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaketUjian {
    pub id_paket: i64,
    pub id_pengawas: i64,
    pub judul_ujian: String,
    pub mata_kuliah: String,
    pub durasi: i64,
    pub jumlah_soal: i64,
    pub acak_soal: i64,
    pub tampilkan_kunci: i64,
    pub created_at: String,
}
