use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JawabanPeserta {
    pub id_jawaban: i64,
    pub id_peserta: i64,
    pub id_soal: i64,
    pub jawaban: Option<String>,
    pub adalah_benar: Option<i64>,
    pub skor_persen: Option<i64>,
    pub catatan: Option<String>,
}
