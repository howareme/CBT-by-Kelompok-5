use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Pengawas {
    pub id_pengawas: i64,
    pub nama: String,
    pub username: String,
    pub password: String,
    pub kode_reset: Option<String>,
    pub created_at: String,
}
