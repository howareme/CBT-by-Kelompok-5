use axum::{
    extract::{Query, State},
    response::{IntoResponse, Json},
    routing::{get, post},
    Form, Router,
};
use axum_extra::extract::cookie::{Key, PrivateCookieJar};
use serde::Deserialize;
use crate::{AppState, db, middleware::auth::AuthPengawas};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/api/health",       get(api_health))
        .route("/api/jawab",        post(api_jawab))
        .route("/api/submit",       post(api_submit))
        .route("/api/pelanggaran",  post(api_pelanggaran))
        .route("/api/monitor",      get(api_monitor))
        .route("/api/baca_notif",   get(api_baca_notif))
}

async fn api_health() -> impl IntoResponse {
    Json(serde_json::json!({"status": "ok", "version": env!("CARGO_PKG_VERSION")}))
}

// ── POST /api/jawab ───────────────────────────────────────────────────────────

#[derive(Deserialize)]
struct JawabForm {
    peserta_id: i64,
    id_soal: i64,
    jawaban: String,
}

async fn api_jawab(
    State(state): State<AppState>,
    jar: PrivateCookieJar<Key>,
    Form(form): Form<JawabForm>,
) -> impl IntoResponse {
    // Verifikasi: session cookie atau peserta sedang berlangsung
    let sess = crate::middleware::session::get_peserta_session(&jar);
    if let Some(ref s) = sess {
        if s.id_peserta != form.peserta_id {
            return Json(serde_json::json!({"error": "forbidden"}));
        }
    } else {
        // Tanpa cookie — pastikan peserta memang sedang mengerjakan
        let p = db::peserta::find(&state.db, form.peserta_id).await.unwrap_or(None);
        let valid = p.map(|p| p.status_pengerjaan == "berlangsung").unwrap_or(false);
        if !valid { return Json(serde_json::json!({"error": "forbidden"})); }
    }
    let soal = db::soal::find(&state.db, form.id_soal).await.unwrap_or(None);
    if soal.is_none() {
        return Json(serde_json::json!({"error": "soal tidak ditemukan"}));
    }
    let soal = soal.unwrap();
    let opsi_labels = if matches!(soal.jenis.as_str(), "pg" | "pgk") {
        let opsi = match db::soal::list_pilihan(&state.db, soal.id_soal).await {
            Ok(opsi) => opsi,
            Err(e) => {
                tracing::error!("gagal memuat opsi soal {}: {}", soal.id_soal, e);
                return Json(serde_json::json!({"error": "gagal memuat pilihan jawaban"}));
            }
        };
        opsi.iter()
            .map(|option| crate::models::soal::label_pilihan(option.urutan_benar.saturating_sub(1).max(0) as usize))
            .collect::<Vec<_>>()
    } else {
        Vec::new()
    };

    // Validate & normalize jawaban
    let jawaban = form.jawaban.trim().to_string();
    let jawaban = match soal.jenis.as_str() {
        "isian" | "uraian" => {
            if jawaban.is_empty() { return Json(serde_json::json!({"error": "jawaban kosong"})); }
            jawaban.chars().take(1000).collect()
        }
        "pgk" => {
            if jawaban.is_empty() {
                String::new()
            } else {
                let labels: Vec<String> = jawaban.split(',').map(|label| label.trim().to_uppercase()).collect();
                if labels.iter().any(|label| !opsi_labels.contains(label))
                    || labels.iter().collect::<std::collections::HashSet<_>>().len() != labels.len()
                {
                    return Json(serde_json::json!({"error": "invalid"}));
                }
                labels.join(",")
            }
        }
        "bs" => {
            let j = jawaban.to_uppercase();
            if !["B","S"].contains(&j.as_str()) { return Json(serde_json::json!({"error": "invalid"})); }
            j
        }
        _ => {
            let j = jawaban.to_uppercase();
            if !opsi_labels.contains(&j) { return Json(serde_json::json!({"error": "invalid"})); }
            j
        }
    };

    if let Err(e) = db::peserta::update_terakhir_aktif(&state.db, form.peserta_id).await {
        tracing::error!("gagal memperbarui aktivitas peserta id={}: {}", form.peserta_id, e);
        return Json(serde_json::json!({"error": "gagal menyimpan jawaban"}));
    }
    if let Err(e) = crate::logic::simpan_jawaban(&state.db, form.peserta_id, &soal, jawaban).await {
        tracing::error!("gagal menyimpan jawaban peserta id={}: {}", form.peserta_id, e);
        return Json(serde_json::json!({"error": "gagal menyimpan jawaban"}));
    }
    if matches!(soal.jenis.as_str(), "isian" | "uraian") {
        let db = state.db.clone();
        let id_peserta = form.peserta_id;
        let id_soal = soal.id_soal;
        tokio::spawn(async move {
            if let Err(e) = crate::ai::grade_submission(&db, id_peserta, id_soal).await {
                tracing::error!(
                    "gagal menilai jawaban AI peserta={} soal={}: {}",
                    id_peserta,
                    id_soal,
                    e
                );
            }
        });
    }

    Json(serde_json::json!({"ok": true}))
}

// ── POST /api/submit ──────────────────────────────────────────────────────────

#[derive(Deserialize)]
struct SubmitForm { peserta_id: i64 }

async fn api_submit(
    State(state): State<AppState>,
    jar: PrivateCookieJar<Key>,
    Form(form): Form<SubmitForm>,
) -> impl IntoResponse {
    // Verifikasi kepemilikan: session cookie atau cocokkan id langsung
    // (session bisa hilang jika browser restart, tapi peserta_id tetap valid)
    let sess = crate::middleware::session::get_peserta_session(&jar);
    if let Some(ref s) = sess {
        if s.id_peserta != form.peserta_id {
            return Json(serde_json::json!({"error": "forbidden"}));
        }
    }
    // Jika tidak ada session tapi peserta_id dikirim, verifikasi bahwa
    // peserta tersebut memang sedang berlangsung (bukan request palsu)
    if sess.is_none() {
        let p = db::peserta::find(&state.db, form.peserta_id).await.unwrap_or(None);
        match p {
            None => return Json(serde_json::json!({"error": "peserta tidak ditemukan"})),
            Some(ref p) if p.status_pengerjaan == "selesai" => {
                // Sudah selesai — anggap sukses (duplikat submit)
                return Json(serde_json::json!({"ok": true}));
            }
            Some(ref p) if p.status_pengerjaan != "berlangsung" && p.status_pengerjaan != "terpental" => {
                return Json(serde_json::json!({"error": "ujian tidak berlangsung"}));
            }
            _ => {}
        }
    }
    match crate::logic::finalisasi_ujian(&state.db, form.peserta_id).await {
        Ok(_) => Json(serde_json::json!({"ok": true})),
        Err(e) => {
            tracing::error!("finalisasi gagal id={}: {}", form.peserta_id, e);
            Json(serde_json::json!({"error": e.to_string()}))
        }
    }
}

// ── POST /api/pelanggaran ─────────────────────────────────────────────────────

#[derive(Deserialize)]
struct PelanggaranForm {
    peserta_id: i64,
    jenis: String,
}

async fn api_pelanggaran(
    State(state): State<AppState>,
    jar: PrivateCookieJar<Key>,
    Form(form): Form<PelanggaranForm>,
) -> impl IntoResponse {
    // Best effort — verify peserta_id against cookie if present
    let sess = crate::middleware::session::get_peserta_session(&jar);
    if let Some(s) = sess {
        if s.id_peserta != form.peserta_id {
            return Json(serde_json::json!({"error": "forbidden"}));
        }
    }

    let p = db::peserta::find(&state.db, form.peserta_id).await.unwrap_or(None);
    if let Some(p) = p {
        if p.status_pengerjaan == "berlangsung" {
            crate::logic::catat_pelanggaran(&state.db, &p, &form.jenis).await.ok();
        }
    }

    Json(serde_json::json!({"ok": true}))
}

// ── GET /api/monitor ──────────────────────────────────────────────────────────

#[derive(Deserialize)]
struct MonitorQuery { id_sesi: i64 }

async fn api_monitor(
    State(state): State<AppState>,
    AuthPengawas(sess): AuthPengawas,
    Query(q): Query<MonitorQuery>,
) -> impl IntoResponse {
    let sesi = db::sesi::find_with_paket_owned(&state.db, q.id_sesi, sess.id_pengawas).await.unwrap_or(None);
    if sesi.is_none() {
        return Json(serde_json::json!({"error": "forbidden"}));
    }

    let peserta_list = db::peserta::list_by_sesi(&state.db, q.id_sesi).await.unwrap_or_default();
    let notifikasi = db::peserta::notif_list_unread(&state.db, q.id_sesi).await.unwrap_or_default();

    let mut peserta_json = Vec::new();
    for p in &peserta_list {
        let jml_jawab: i64 = state.db.call({
            let id = p.id_peserta;
            move |conn| {
                let n: i64 = conn.query_row(
                    "SELECT COUNT(*) FROM jawaban_peserta WHERE id_peserta=?1 AND jawaban IS NOT NULL AND jawaban != ''",
                    rusqlite::params![id], |r| r.get(0)
                )?;
                Ok(n)
            }
        }).await.unwrap_or(0);

        let sisa_tampil = if p.status_pengerjaan == "berlangsung" {
            format!("{}:{:02}", p.sisa_waktu / 60, p.sisa_waktu % 60)
        } else {
            "—".to_string()
        };

        peserta_json.push(serde_json::json!({
            "id_peserta": p.id_peserta,
            "nama": p.nama,
            "nim": p.nim,
            "status_pengerjaan": p.status_pengerjaan,
            "status_pelanggaran": p.status_pelanggaran,
            "jumlah_pelanggaran": p.jumlah_pelanggaran,
            "jml_jawab": jml_jawab,
            "sisa_tampil": sisa_tampil,
        }));
    }

    let notif_json: Vec<serde_json::Value> = notifikasi.iter().map(|(id, pesan)| {
        serde_json::json!({"id_notif": id, "pesan": pesan})
    }).collect();

    Json(serde_json::json!({
        "peserta": peserta_json,
        "notifikasi": notif_json,
    }))
}

// ── GET /api/baca_notif ───────────────────────────────────────────────────────

#[derive(Deserialize)]
struct BacaNotifQuery { id: i64 }

async fn api_baca_notif(
    State(state): State<AppState>,
    AuthPengawas(_sess): AuthPengawas,
    Query(q): Query<BacaNotifQuery>,
) -> impl IntoResponse {
    db::peserta::notif_baca(&state.db, q.id).await.ok();
    Json(serde_json::json!({"ok": true}))
}
