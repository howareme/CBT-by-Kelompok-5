use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SesiUjian {
    pub id_sesi: i64,
    pub id_paket: i64,
    pub id_pengawas: i64,
    pub kode_ujian: String,
    pub status: String,
    pub waktu_mulai: String,
    pub waktu_selesai: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SesiWithPaket {
    pub id_sesi: i64,
    pub id_paket: i64,
    pub id_pengawas: i64,
    pub kode_ujian: String,
    pub status: String,
    pub waktu_mulai: String,
    pub waktu_selesai: Option<String>,
    pub judul_ujian: String,
    pub mata_kuliah: String,
    pub durasi: i64,
    pub acak_soal: i64,
    pub tampilkan_kunci: i64,
    pub jumlah_soal: i64,
}
