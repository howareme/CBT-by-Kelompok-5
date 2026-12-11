use axum_extra::extract::cookie::{Cookie, Key, PrivateCookieJar};
use serde::{Deserialize, Serialize};
use crate::models::pengawas::Pengawas;
use crate::models::sesi::SesiWithPaket;
use crate::models::peserta::PesertaUjian;

pub const COOKIE_PENGAWAS: &str = "cbt_sess";
pub const COOKIE_PESERTA: &str = "cbt_peserta";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionPengawas {
    pub id_pengawas: i64,
    pub nama: String,
    pub username: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionPeserta {
    pub id_peserta: i64,
    pub id_sesi: i64,
    pub nim: String,
    pub nama: String,
    pub status_pengerjaan: String,
    pub status_pelanggaran: String,
    pub sisa_waktu: i64,
    pub catatan_pengawas: Option<String>,
    // Sesi context
    pub judul_ujian: String,
    pub mata_kuliah: String,
    pub durasi: i64,
    pub acak_soal: i64,
    pub tampilkan_kunci: i64,
    pub id_paket: i64,
}

impl From<&Pengawas> for SessionPengawas {
    fn from(p: &Pengawas) -> Self {
        Self {
            id_pengawas: p.id_pengawas,
            nama: p.nama.clone(),
            username: p.username.clone(),
        }
    }
}

impl SessionPeserta {
    pub fn new(p: &PesertaUjian, s: &SesiWithPaket) -> Self {
        Self {
            id_peserta: p.id_peserta,
            id_sesi: p.id_sesi,
            nim: p.nim.clone(),
            nama: p.nama.clone(),
            status_pengerjaan: p.status_pengerjaan.clone(),
            status_pelanggaran: p.status_pelanggaran.clone(),
            sisa_waktu: p.sisa_waktu,
            catatan_pengawas: p.catatan_pengawas.clone(),
            judul_ujian: s.judul_ujian.clone(),
            mata_kuliah: s.mata_kuliah.clone(),
            durasi: s.durasi,
            acak_soal: s.acak_soal,
            tampilkan_kunci: s.tampilkan_kunci,
            id_paket: s.id_paket,
        }
    }

    pub fn update_from_peserta(&mut self, p: &PesertaUjian) {
        self.status_pengerjaan = p.status_pengerjaan.clone();
        self.status_pelanggaran = p.status_pelanggaran.clone();
        self.sisa_waktu = p.sisa_waktu;
        self.catatan_pengawas = p.catatan_pengawas.clone();
    }
}

pub fn set_pengawas_cookie(jar: PrivateCookieJar, sess: &SessionPengawas) -> PrivateCookieJar {
    let json = serde_json::to_string(sess).unwrap_or_default();
    let cookie = Cookie::build((COOKIE_PENGAWAS, json))
        .path("/")
        .http_only(true)
        .same_site(axum_extra::extract::cookie::SameSite::Lax)
        .build();
    jar.add(cookie)
}

pub fn set_peserta_cookie(jar: PrivateCookieJar, sess: &SessionPeserta) -> PrivateCookieJar {
    let json = serde_json::to_string(sess).unwrap_or_default();
    let cookie = Cookie::build((COOKIE_PESERTA, json))
        .path("/")
        .http_only(true)
        .same_site(axum_extra::extract::cookie::SameSite::Lax)
        .build();
    jar.add(cookie)
}

pub fn clear_pengawas_cookie(jar: PrivateCookieJar) -> PrivateCookieJar {
    jar.remove(Cookie::build(COOKIE_PENGAWAS).path("/").build())
}

pub fn clear_peserta_cookie(jar: PrivateCookieJar) -> PrivateCookieJar {
    jar.remove(Cookie::build(COOKIE_PESERTA).path("/").build())
}

pub fn get_pengawas_session(jar: &PrivateCookieJar) -> Option<SessionPengawas> {
    jar.get(COOKIE_PENGAWAS)
        .and_then(|c| serde_json::from_str(c.value()).ok())
}

pub fn get_peserta_session(jar: &PrivateCookieJar) -> Option<SessionPeserta> {
    jar.get(COOKIE_PESERTA)
        .and_then(|c| serde_json::from_str(c.value()).ok())
}

/// Shared app state key for cookie signing
pub fn cookie_key() -> Key {
    // In production, load from env/file. Here we use a fixed key for simplicity.
    // 64 bytes for HMAC-SHA256
    let secret = b"cbt-app-secret-key-must-be-64-bytes-long-padded-to-64-bytes!!!!!";
    Key::from(secret)
}
