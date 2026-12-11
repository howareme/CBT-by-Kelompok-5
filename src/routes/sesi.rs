use axum::{
    extract::{Query, State},
    response::{Html, IntoResponse, Redirect},
    routing::{get},
    Form, Router,
};
use serde::Deserialize;
use crate::{AppState, db, middleware::auth::AuthPengawas};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/pengawas/sesi_ujian", get(sesi_get).post(sesi_post))
        .route("/pengawas/monitor", get(monitor_get).post(monitor_post))
        .route("/pengawas/qr_tampil", get(qr_tampil))
}

fn sidebar_active(page: &str, current: &str) -> &'static str {
    if page == current { "active" } else { "" }
}

fn layout_open(title: &str, page: &str, username: &str) -> String {
    format!(r#"<!DOCTYPE html>
<html lang="id"><head>
<meta charset="UTF-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>{title} — CBT</title>
<link rel="stylesheet" href="/static/vendor/bootstrap.css">
<link rel="stylesheet" href="/static/vendor/bootstrap-icons.css">
<link rel="stylesheet" href="/static/css/style.css">
</head><body>
<nav class="navbar navbar-dark bg-primary px-3">
  <span class="navbar-brand fw-bold"><i class="bi bi-clipboard2-check"></i> CBT Pengawas</span>
  <div class="d-flex align-items-center gap-3">
    <span class="text-white small"><i class="bi bi-person-circle"></i> {username}</span>
    <a href="/pengawas/logout" class="btn btn-sm btn-outline-light">Keluar</a>
  </div>
</nav>
<div class="container-fluid"><div class="row">
  <nav class="col-md-2 bg-light border-end min-vh-100 pt-3 sidebar">
    <ul class="nav flex-column">
      <li class="nav-item"><a class="nav-link {d}" href="/pengawas/dashboard"><i class="bi bi-speedometer2"></i> Dashboard</a></li>
      <li class="nav-item"><a class="nav-link {b}" href="/pengawas/bank_soal"><i class="bi bi-file-earmark-text"></i> Bank Soal</a></li>
      <li class="nav-item"><a class="nav-link {p}" href="/pengawas/paket_ujian"><i class="bi bi-collection"></i> Paket Ujian</a></li>
      <li class="nav-item"><a class="nav-link {s}" href="/pengawas/sesi_ujian"><i class="bi bi-play-circle"></i> Sesi Ujian</a></li>
      <li class="nav-item"><a class="nav-link {r}" href="/pengawas/rekap_nilai"><i class="bi bi-bar-chart"></i> Rekap Nilai</a></li>
      <li class="nav-item"><a class="nav-link {pr}" href="/pengawas/profil"><i class="bi bi-person-gear"></i> Profil</a></li>
    </ul>
  </nav>
  <main class="col-md-10 pt-4 px-4">"#,
        title = db::e(title),
        username = db::e(username),
        d = sidebar_active("dashboard", page),
        b = sidebar_active("bank", page),
        p = sidebar_active("paket", page),
        s = sidebar_active("sesi", page),
        r = sidebar_active("rekap", page),
        pr = sidebar_active("profil", page),
    )
}

fn layout_close() -> &'static str {
    r#"  </main></div></div>
<script src="/static/vendor/bootstrap.js"></script>
</body></html>"#
}

// ── Sesi Ujian ────────────────────────────────────────────────────────────────

async fn sesi_get(
    State(state): State<AppState>,
    AuthPengawas(sess): AuthPengawas,
) -> impl IntoResponse {
    render_sesi(&state, &sess, "").await
}

#[derive(Deserialize)]
struct SesiForm {
    id_paket: i64,
}

async fn sesi_post(
    State(state): State<AppState>,
    AuthPengawas(sess): AuthPengawas,
    Form(form): Form<SesiForm>,
) -> impl IntoResponse {
    let paket = db::paket::find_owned(&state.db, form.id_paket, sess.id_pengawas).await.unwrap_or(None);
    if paket.is_none() {
        return render_sesi(&state, &sess, "Paket tidak ditemukan.").await.into_response();
    }
    let jml_soal = db::soal::count_by_paket(&state.db, form.id_paket).await.unwrap_or(0);
    if jml_soal == 0 {
        return render_sesi(&state, &sess, "Paket ini belum memiliki soal.").await.into_response();
    }
    let kode = db::generate_kode(&state.db).await.unwrap_or_else(|_| "XXXXXXXX".to_string());
    let id = db::sesi::insert(&state.db, form.id_paket, sess.id_pengawas, kode).await.unwrap_or(0);
    Redirect::to(&format!("/pengawas/monitor?id_sesi={}&baru=1", id)).into_response()
}

async fn render_sesi(state: &AppState, sess: &crate::middleware::session::SessionPengawas, error: &str) -> Html<String> {
    let pakets = db::paket::list_by_pengawas(&state.db, sess.id_pengawas).await.unwrap_or_default();
    let riwayat = db::sesi::list_by_pengawas(&state.db, sess.id_pengawas).await.unwrap_or_default();

    let err_html = if !error.is_empty() { format!(r#"<div class="alert alert-danger">{}</div>"#, db::e(error)) } else { String::new() };

    let mut paket_opts = String::new();
    for pk in &pakets {
        paket_opts += &format!(r#"<option value="{}">{} ({} soal)</option>"#,
            pk.id_paket, db::e(&pk.judul_ujian), pk.jumlah_soal);
    }

    let mut rows = String::new();
    for r in &riwayat {
        let peserta_count: i64 = state.db.call({
            let id_sesi = r.id_sesi;
            move |conn| {
                let n: i64 = conn.query_row("SELECT COUNT(*) FROM peserta_ujian WHERE id_sesi=?1", rusqlite::params![id_sesi], |r| r.get(0))?;
                Ok(n)
            }
        }).await.unwrap_or(0);
        let status_badge = if r.status == "aktif" { "warning text-dark" } else { "secondary" };
        let aksi = if r.status == "aktif" {
            format!(r#"<a href="/pengawas/monitor?id_sesi={id}" class="btn btn-sm btn-warning">Monitor</a>
<a href="/pengawas/qr_tampil?id_sesi={id}" class="btn btn-sm btn-outline-success"><i class="bi bi-qr-code"></i> QR</a>"#, id = r.id_sesi)
        } else {
            format!(r#"<a href="/pengawas/rekap_nilai?id_sesi={id}" class="btn btn-sm btn-outline-primary">Rekap</a>"#, id = r.id_sesi)
        };
        rows += &format!(r#"<tr>
  <td><span class="font-monospace fw-bold">{kode}</span></td>
  <td>{judul}<br><small class="text-muted">{mapel}</small></td>
  <td>{peserta}</td>
  <td><span class="badge bg-{badge}">{status}</span></td>
  <td class="small">{waktu}</td>
  <td>{aksi}</td>
</tr>"#,
            kode = db::e(&r.kode_ujian),
            judul = db::e(&r.judul_ujian),
            mapel = db::e(&r.mata_kuliah),
            peserta = peserta_count,
            badge = status_badge,
            status = r.status,
            waktu = &r.waktu_mulai[..16],
            aksi = aksi,
        );
    }
    if rows.is_empty() {
        rows = r#"<tr><td colspan="6" class="text-center text-muted py-3">Belum ada sesi.</td></tr>"#.to_string();
    }

    let body = format!(r#"<h4 class="mb-3">Sesi Ujian</h4>
{err_html}
<div class="row g-4">
  <div class="col-md-4">
    <div class="card border-0 shadow-sm">
      <div class="card-header bg-white fw-semibold">Mulai Sesi Baru</div>
      <div class="card-body">
        <form method="post">
          <div class="mb-3"><label class="form-label small">Pilih Paket Ujian</label>
            <select name="id_paket" class="form-select form-select-sm" required>
              <option value="">— Pilih Paket —</option>
              {paket_opts}
            </select>
          </div>
          <button class="btn btn-primary w-100"><i class="bi bi-play-fill"></i> Mulai Sesi Ujian</button>
        </form>
      </div>
    </div>
  </div>
  <div class="col-md-8">
    <div class="card border-0 shadow-sm">
      <div class="card-header bg-white fw-semibold">Riwayat Sesi</div>
      <div class="table-responsive">
        <table class="table table-hover mb-0">
          <thead class="table-light"><tr><th>Kode</th><th>Ujian</th><th>Peserta</th><th>Status</th><th>Mulai</th><th></th></tr></thead>
          <tbody>{rows}</tbody>
        </table>
      </div>
    </div>
  </div>
</div>"#,
        err_html = err_html, paket_opts = paket_opts, rows = rows,
    );

    Html(format!("{}{}{}", layout_open("Sesi Ujian", "sesi", &sess.username), body, layout_close()))
}

// ── Monitor ───────────────────────────────────────────────────────────────────

#[derive(Deserialize)]
struct MonitorQuery {
    id_sesi: i64,
    baru: Option<String>,
}

#[derive(Deserialize)]
struct MonitorForm {
    akhiri: Option<String>,
    peringatan: Option<String>,
    id_peserta: Option<i64>,
    level: Option<String>,
    catatan: Option<String>,
}

async fn monitor_get(
    State(state): State<AppState>,
    AuthPengawas(sess): AuthPengawas,
    Query(q): Query<MonitorQuery>,
) -> impl IntoResponse {
    let sesi = db::sesi::find_with_paket_owned(&state.db, q.id_sesi, sess.id_pengawas).await.unwrap_or(None);
    match sesi {
        None => Html(format!("{}<div class=\"alert alert-danger\">Sesi tidak ditemukan.</div>{}",
            layout_open("Monitor","sesi",&sess.username), layout_close())),
        Some(sesi) => {
            render_monitor(&state, &sess, &sesi, q.baru.is_some()).await
        }
    }
}

async fn monitor_post(
    State(state): State<AppState>,
    AuthPengawas(sess): AuthPengawas,
    Query(q): Query<MonitorQuery>,
    Form(form): Form<MonitorForm>,
) -> impl IntoResponse {
    let sesi = db::sesi::find_with_paket_owned(&state.db, q.id_sesi, sess.id_pengawas).await.unwrap_or(None);
    if sesi.is_none() {
        return Redirect::to("/pengawas/sesi_ujian").into_response();
    }
    let sesi = sesi.unwrap();

    if form.akhiri.is_some() {
        // Finalize all unfinished
        let belum = db::peserta::list_belum_selesai(&state.db, q.id_sesi).await.unwrap_or_default();
        for id_p in belum {
            crate::logic::finalisasi_ujian(&state.db, id_p).await.ok();
        }
        let _ = db::sesi::selesai(&state.db, q.id_sesi).await;
        return Redirect::to(&format!("/pengawas/rekap_nilai?id_sesi={}", q.id_sesi)).into_response();
    }

    if form.peringatan.is_some() {
        if sesi.status != "aktif" {
            return (axum::http::StatusCode::BAD_REQUEST,
                axum::Json(serde_json::json!({"error": "Sesi sudah tidak aktif."}))).into_response();
        }
        let Some(id_p) = form.id_peserta else {
            return (axum::http::StatusCode::BAD_REQUEST,
                axum::Json(serde_json::json!({"error": "Peserta tidak valid."}))).into_response();
        };
        let level = match form.level.as_deref() {
            Some("hijau") => "hijau",
            Some("kuning") => "kuning",
            Some("merah") => "merah",
            _ => return (axum::http::StatusCode::BAD_REQUEST,
                axum::Json(serde_json::json!({"error": "Tingkat peringatan tidak valid."}))).into_response(),
        };
        let peserta = match db::peserta::find(&state.db, id_p).await {
            Ok(Some(p)) if p.id_sesi == q.id_sesi && p.status_pengerjaan != "selesai" => p,
            Ok(_) => return (axum::http::StatusCode::BAD_REQUEST,
                axum::Json(serde_json::json!({"error": "Peserta tidak ditemukan atau sudah selesai."}))).into_response(),
            Err(e) => {
                tracing::error!("gagal memuat peserta {} untuk peringatan: {}", id_p, e);
                return (axum::http::StatusCode::INTERNAL_SERVER_ERROR,
                    axum::Json(serde_json::json!({"error": "Gagal memuat peserta."}))).into_response();
            }
        };
        let catatan = form.catatan.map(|s| s.trim().to_string()).filter(|s| !s.is_empty());
        if let Err(e) = db::peserta::beri_peringatan(&state.db, id_p, q.id_sesi, level.to_string(), catatan.clone()).await {
            tracing::error!("gagal mengubah peringatan peserta {}: {}", id_p, e);
            return (axum::http::StatusCode::INTERNAL_SERVER_ERROR,
                axum::Json(serde_json::json!({"error": "Gagal menyimpan peringatan."}))).into_response();
        }
        if let Err(e) = db::peserta::log_pelanggaran_manual(&state.db, id_p, level.to_string(), catatan.clone()).await {
            tracing::error!("gagal mencatat peringatan peserta {}: {}", id_p, e);
            return (axum::http::StatusCode::INTERNAL_SERVER_ERROR,
                axum::Json(serde_json::json!({"error": "Peringatan tersimpan, tetapi gagal mencatat riwayat."}))).into_response();
        }
        let pesan = if let Some(cat) = catatan.as_ref() {
            format!("Status peringatan {} untuk {} ({}): {}", level, peserta.nama, peserta.nim, cat)
        } else {
            format!("Status peringatan {} untuk {} ({})", level, peserta.nama, peserta.nim)
        };
        if let Err(e) = db::peserta::notif_insert(&state.db, q.id_sesi, id_p, pesan).await {
            tracing::error!("gagal mengirim notifikasi peringatan ke peserta {}: {}", id_p, e);
            return (axum::http::StatusCode::INTERNAL_SERVER_ERROR,
                axum::Json(serde_json::json!({"error": "Peringatan tersimpan, tetapi notifikasi gagal dikirim."}))).into_response();
        }
        return axum::Json(serde_json::json!({"ok": true})).into_response();
    }

    render_monitor(&state, &sess, &sesi, false).await.into_response()
}

async fn render_monitor(
    state: &AppState,
    sess: &crate::middleware::session::SessionPengawas,
    sesi: &crate::models::sesi::SesiWithPaket,
    baru: bool,
) -> Html<String> {
    use std::time::{SystemTime, UNIX_EPOCH};
    let _now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs() as i64;

    let peserta_list = db::peserta::list_by_sesi(&state.db, sesi.id_sesi).await.unwrap_or_default();

    let total = peserta_list.len();
    let aktif = peserta_list.iter().filter(|p| p.status_pengerjaan == "berlangsung").count();
    let selesai = peserta_list.iter().filter(|p| p.status_pengerjaan == "selesai").count();
    let pelanggaran = peserta_list.iter().filter(|p| p.status_pelanggaran != "hijau").count();

    let link_lokal = format!("http://localhost:8080/peserta/login?kode={}", sesi.kode_ujian);
    let link_lan   = db::url_peserta(&sesi.kode_ujian);
    let qr_b64     = generate_qr_base64(&link_lan);

    let baru_banner = if baru && sesi.status == "aktif" {
        format!(r#"<div class="card border-0 mb-3 shadow" style="background:#f0fff4">
  <div class="card-body py-3">
    <div class="text-success fw-bold mb-2"><i class="bi bi-check-circle-fill"></i> Sesi ujian berhasil dimulai!</div>
    <div class="row g-3 align-items-start">
      <div class="col-md-7">
        <div class="small text-muted mb-1">Link untuk peserta (dari HP/laptop yang terhubung Wi-Fi yang sama):</div>
        <div class="d-flex align-items-center gap-2 mb-2 flex-wrap">
          <span class="badge bg-primary">Wi-Fi</span>
          <code class="bg-white border rounded px-2 py-1 user-select-all small" id="link-lan">{link_lan}</code>
          <button class="btn btn-sm btn-outline-secondary" onclick="navigator.clipboard.writeText(document.getElementById('link-lan').textContent.trim()).then(()=>this.textContent='✓ Tersalin!')">Salin</button>
        </div>
        <div class="d-flex align-items-center gap-2 flex-wrap">
          <span class="badge bg-secondary">Laptop Ini</span>
          <code class="bg-white border rounded px-2 py-1 user-select-all small" id="link-lokal">{link_lokal}</code>
        </div>
        <div class="text-muted small mt-2">Kode Ujian: <strong class="font-monospace text-primary fs-4 letter-spacing">{kode}</strong></div>
      </div>
      <div class="col-md-5 text-center">
        <div class="small text-muted mb-1">Atau scan QR ini:</div>
        <img src="data:image/png;base64,{qr}" alt="QR" style="max-width:160px;image-rendering:pixelated;border:4px solid white;box-shadow:0 2px 8px rgba(0,0,0,.15)">
        <div class="mt-1"><a href="/pengawas/qr_tampil?id_sesi={sesi_id}" class="btn btn-sm btn-outline-success" target="_blank"><i class="bi bi-arrows-fullscreen"></i> QR Layar Penuh</a></div>
      </div>
    </div>
  </div>
</div>"#,
        link_lan = link_lan, link_lokal = link_lokal,
        kode = sesi.kode_ujian, qr = qr_b64, sesi_id = sesi.id_sesi)
    } else if sesi.status == "aktif" {
        format!(r#"<div class="card border-0 mb-3 shadow-sm">
  <div class="card-body py-2">
    <div class="d-flex flex-wrap justify-content-between align-items-center gap-2">
      <div>
        <span class="small text-muted">Link peserta: </span>
        <code class="small user-select-all" id="link-lan-top">{link_lan}</code>
        <button class="btn btn-xs btn-sm btn-outline-secondary ms-1" onclick="navigator.clipboard.writeText(document.getElementById('link-lan-top').textContent.trim()).then(()=>this.textContent='✓')">Salin</button>
      </div>
      <div class="d-flex align-items-center gap-2">
        <span class="font-monospace fw-bold fs-5 text-primary">{kode}</span>
        <a href="/pengawas/qr_tampil?id_sesi={sesi_id}" class="btn btn-sm btn-outline-success"><i class="bi bi-qr-code"></i> QR</a>
      </div>
    </div>
  </div>
</div>"#,
        link_lan = link_lan, kode = sesi.kode_ujian, sesi_id = sesi.id_sesi)
    } else { String::new() };

    let mut rows = String::new();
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
            if let Some(wm) = &p.waktu_mulai {
                // Parse datetime from "YYYY-MM-DD HH:MM:SS"
                let berjalan = {
                    // Best effort parse
                    let parts: Vec<&str> = wm.split(['T',' ']).collect();
                    if parts.len() >= 2 {
                        let date_parts: Vec<&str> = parts[0].split('-').collect();
                        let time_parts: Vec<&str> = parts[1].split(':').collect();
                        if date_parts.len() == 3 && time_parts.len() >= 2 {
                            // Simple calculation: use epoch difference
                            // We'll just approximate from stored sisa_waktu and current time
                            0i64 // Will be computed on client
                        } else { 0 }
                    } else { 0 }
                };
                let sisa = (p.sisa_waktu - berjalan).max(0);
                format!("{}:{:02}", sisa / 60, sisa % 60)
            } else { "—".to_string() }
        } else if p.status_pengerjaan == "selesai" {
            "—".to_string()
        } else {
            if p.sisa_waktu > 0 { format!("{}:{:02}", p.sisa_waktu / 60, p.sisa_waktu % 60) }
            else { "—".to_string() }
        };

        let st = &p.status_pelanggaran;
        let pg = &p.status_pengerjaan;
        let row_class = if pg == "selesai" { "status-selesai" } else { &format!("status-{}", st) };

        let status_badge = match pg.as_str() {
            "selesai" => r#"<span class="badge badge-selesai">Selesai</span>"#.to_string(),
            "terpental" => r#"<span class="badge badge-kuning">Terpental</span>"#.to_string(),
            "berlangsung" => r#"<span class="badge badge-hijau">Mengerjakan</span>"#.to_string(),
            _ => r#"<span class="badge bg-secondary">Belum Mulai</span>"#.to_string(),
        };
        let violation_badge = if st != "hijau" {
            format!(r#"<span class="badge badge-{} ms-1">{}</span>"#, st, {let mut c = st.chars(); c.next().map(|x| x.to_uppercase().to_string() + c.as_str()).unwrap_or_default()})
        } else { String::new() };

        let aksi = if pg != "selesai" {
            format!(r##"<button class="btn btn-sm btn-outline-warning btn-beri-peringatan"
  data-id="{id}" data-nama="{nama}" data-status="{st}"
  data-bs-toggle="modal" data-bs-target="#modal-peringatan">
  <i class="bi bi-flag"></i> Peringatan
</button>"##, id = p.id_peserta, nama = db::e(&p.nama), st = st)
        } else { r#"<span class="text-muted small">—</span>"#.to_string() };

        rows += &format!(r#"<tr class="{row_class}" id="row-{id}" data-id="{id}">
  <td class="fw-semibold">{nama}</td>
  <td>{nim}</td>
  <td>{status_badge}{violation_badge}</td>
  <td>{jml_jawab}</td>
  <td class="font-monospace sisa-waktu">{sisa}</td>
  <td>{jml_p}</td>
  <td>{aksi}</td>
</tr>"#,
            row_class = row_class, id = p.id_peserta,
            nama = db::e(&p.nama), nim = db::e(&p.nim),
            status_badge = status_badge, violation_badge = violation_badge,
            jml_jawab = jml_jawab, sisa = sisa_tampil,
            jml_p = p.jumlah_pelanggaran, aksi = aksi,
        );
    }
    if rows.is_empty() {
        rows = r#"<tr><td colspan="7" class="text-center text-muted py-3">Menunggu peserta login...</td></tr>"#.to_string();
    }

    let akhiri_btn = if sesi.status == "aktif" {
        format!(r#"<form method="post">
  <button name="akhiri" value="1" class="btn btn-danger"
          onclick="return confirm('Yakin mengakhiri sesi? Peserta yang belum selesai akan dihentikan.')">
    <i class="bi bi-stop-circle"></i> Akhiri Sesi Ujian
  </button>
</form>"#)
    } else {
        format!(r#"<a href="/pengawas/rekap_nilai?id_sesi={}" class="btn btn-primary">
  <i class="bi bi-bar-chart"></i> Lihat Rekap Nilai
</a>"#, sesi.id_sesi)
    };

    let sesi_aktif_js = if sesi.status == "aktif" { "true" } else { "false" };

    let body = format!(r#"
<div class="d-flex justify-content-between align-items-start mb-3">
  <div>
    <h4 class="mb-0">{judul}</h4>
    <span class="text-muted small">{mapel} · {durasi} menit</span>
  </div>
  <div class="text-end">
    <div class="fs-4 font-monospace fw-bold text-primary mb-1">{kode}</div>
    <div class="text-muted small">Kode Ujian</div>
  </div>
</div>
{baru_banner}
<div class="row g-2 mb-3">
  <div class="col-6 col-md-3"><div class="card border-0 shadow-sm text-center py-2">
    <div class="fs-4 fw-bold text-secondary" id="stat-total">{total}</div>
    <div class="text-muted small">Total</div></div></div>
  <div class="col-6 col-md-3"><div class="card border-0 shadow-sm text-center py-2">
    <div class="fs-4 fw-bold text-primary" id="stat-mengerjakan">{aktif}</div>
    <div class="text-muted small">Mengerjakan</div></div></div>
  <div class="col-6 col-md-3"><div class="card border-0 shadow-sm text-center py-2">
    <div class="fs-4 fw-bold text-info" id="stat-selesai">{selesai}</div>
    <div class="text-muted small">Selesai</div></div></div>
  <div class="col-6 col-md-3"><div class="card border-0 shadow-sm text-center py-2">
    <div class="fs-4 fw-bold text-danger" id="stat-pelanggaran">{pelanggaran}</div>
    <div class="text-muted small">Pelanggaran</div></div></div>
</div>
<div class="card border-0 shadow-sm mb-3">
  <div class="table-responsive">
    <table class="table table-hover mb-0" id="tbl-peserta">
      <thead class="table-light">
        <tr><th>Nama</th><th>NIM</th><th>Status</th><th>Jawaban</th><th>Sisa Waktu</th><th>Pelanggaran</th><th>Tindakan</th></tr>
      </thead>
      <tbody>{rows}</tbody>
    </table>
  </div>
</div>
{akhiri_btn}
<div id="notif-container"></div>
<!-- Modal peringatan -->
<div class="modal fade" id="modal-peringatan" tabindex="-1">
  <div class="modal-dialog"><div class="modal-content">
    <div class="modal-header">
      <h5 class="modal-title"><i class="bi bi-flag-fill text-warning"></i> Beri Peringatan</h5>
      <button type="button" class="btn-close" data-bs-dismiss="modal"></button>
    </div>
    <div class="modal-body">
      <p class="mb-3">Peserta: <strong id="modal-nama-peserta"></strong></p>
      <div class="mb-3">
        <label class="form-label fw-semibold">Tingkat Peringatan</label>
        <div class="d-flex gap-3">
          <div class="form-check"><input class="form-check-input" type="radio" name="modal_level" id="level-hijau" value="hijau">
            <label class="form-check-label" for="level-hijau"><span class="badge badge-hijau px-2 py-1">Hijau</span></label></div>
          <div class="form-check"><input class="form-check-input" type="radio" name="modal_level" id="level-kuning" value="kuning" checked>
            <label class="form-check-label" for="level-kuning"><span class="badge badge-kuning px-2 py-1">Kuning</span></label></div>
          <div class="form-check"><input class="form-check-input" type="radio" name="modal_level" id="level-merah" value="merah">
            <label class="form-check-label" for="level-merah"><span class="badge badge-merah px-2 py-1">Merah</span></label></div>
        </div>
      </div>
      <div class="mb-1">
        <label class="form-label fw-semibold">Catatan <span class="text-muted fw-normal">(opsional)</span></label>
        <textarea id="modal-catatan" class="form-control" rows="3"></textarea>
      </div>
      <div id="peringatan-error" class="alert alert-danger mt-3 mb-0 d-none" role="alert"></div>
    </div>
    <div class="modal-footer">
      <button class="btn btn-secondary" data-bs-dismiss="modal">Batal</button>
      <button class="btn btn-warning" id="btn-kirim-peringatan"><i class="bi bi-flag-fill"></i> Kirim Peringatan</button>
    </div>
  </div></div>
</div>
<script>
const SESI_ID = {sesi_id};
const SESI_AKTIF = {sesi_aktif};
let targetPesertaId = null;
let pollingMonitor = false;
const shownNotifs = new Set();

function pollMonitor() {{
  if (!SESI_AKTIF || pollingMonitor) return;
  pollingMonitor = true;
  fetch('/api/monitor?id_sesi=' + SESI_ID, {{cache:'no-store'}})
    .then(r => r.json())
    .then(data => {{
      let pesertaBaru = false;
      let aktif=0, selesai=0, pelanggaran=0;
      data.peserta.forEach(p => {{
        const row = document.getElementById('row-' + p.id_peserta);
        if (!row) {{ pesertaBaru = true; return; }}
        const statusCell = row.cells[2];
        row.className = p.status_pengerjaan === 'selesai' ? 'status-selesai' : 'status-' + p.status_pelanggaran;
        statusCell.innerHTML = '';
        const labels = {{selesai:['badge-selesai','Selesai'],terpental:['badge-kuning','Terpental'],berlangsung:['badge-hijau','Mengerjakan']}};
        const info = labels[p.status_pengerjaan] || ['bg-secondary','Belum Mulai'];
        statusCell.innerHTML = `<span class="badge ${{info[0]}}">${{info[1]}}</span>`;
        if (p.status_pelanggaran !== 'hijau') statusCell.innerHTML += ` <span class="badge badge-${{p.status_pelanggaran}}">${{p.status_pelanggaran}}</span>`;
        row.cells[3].textContent = p.jml_jawab;
        row.cells[5].textContent = p.jumlah_pelanggaran;
        const sisaEl = row.querySelector('.sisa-waktu');
        if (sisaEl) sisaEl.textContent = p.sisa_tampil;
        if (p.status_pengerjaan === 'berlangsung') aktif++;
        if (p.status_pengerjaan === 'selesai') selesai++;
        if (p.status_pelanggaran !== 'hijau') pelanggaran++;
      }});
      if (pesertaBaru) {{ location.reload(); return; }}
      document.getElementById('stat-total').textContent = data.peserta.length;
      document.getElementById('stat-mengerjakan').textContent = aktif;
      document.getElementById('stat-selesai').textContent = selesai;
      document.getElementById('stat-pelanggaran').textContent = pelanggaran;
      data.notifikasi.forEach(n => showNotif(n.pesan, n.id_notif));
    }})
    .catch(console.error)
    .finally(() => {{ pollingMonitor = false; }});
}}

function showNotif(pesan, id) {{
  if (shownNotifs.has(id)) return;
  shownNotifs.add(id);
  const el = document.createElement('div');
  el.className = 'notif-item alert alert-warning alert-dismissible shadow mb-2';
  const icon = document.createElement('i');
  icon.className = 'bi bi-exclamation-triangle-fill me-2';
  const text = document.createElement('span');
  text.textContent = pesan;
  const close = document.createElement('button');
  close.type = 'button';
  close.className = 'btn-close';
  close.dataset.bsDismiss = 'alert';
  el.append(icon, text, close);
  document.getElementById('notif-container').appendChild(el);
  fetch('/api/baca_notif?id=' + id);
  setTimeout(() => el.remove(), 8000);
}}

document.querySelectorAll('.btn-beri-peringatan').forEach(btn => {{
  btn.addEventListener('click', function() {{
    targetPesertaId = this.dataset.id;
    document.getElementById('modal-nama-peserta').textContent = this.dataset.nama;
    const st = this.dataset.status;
    const level = st === 'hijau' ? 'kuning' : (st === 'kuning' ? 'merah' : 'hijau');
    document.getElementById('level-' + level).checked = true;
    document.getElementById('modal-catatan').value = '';
    document.getElementById('peringatan-error').classList.add('d-none');
  }});
}});

document.getElementById('btn-kirim-peringatan')?.addEventListener('click', function() {{
  if (!targetPesertaId) return;
  const level = document.querySelector('input[name="modal_level"]:checked').value;
  const catatan = document.getElementById('modal-catatan').value.trim();
  const data = new URLSearchParams({{peringatan:'1',id_peserta:targetPesertaId,level,catatan}});
  this.disabled = true;
  fetch('?id_sesi=' + SESI_ID, {{method:'POST',body:data}})
    .then(async r => {{
      const result = await r.json();
      if (!r.ok || result.error) throw new Error(result.error || 'Gagal menyimpan peringatan.');
    }})
    .then(() => {{ bootstrap.Modal.getInstance(document.getElementById('modal-peringatan')).hide(); location.reload(); }})
    .catch(error => {{
      const alert = document.getElementById('peringatan-error');
      alert.textContent = error.message;
      alert.classList.remove('d-none');
      this.disabled = false;
    }});
}});

if (SESI_AKTIF) {{
  pollMonitor();
  setInterval(pollMonitor, 3000);
  document.addEventListener('visibilitychange', () => {{ if (!document.hidden) pollMonitor(); }});
}}
</script>"#,
        judul = db::e(&sesi.judul_ujian),
        mapel = db::e(&sesi.mata_kuliah),
        durasi = sesi.durasi,
        kode = db::e(&sesi.kode_ujian),
        baru_banner = baru_banner,
        total = total, aktif = aktif, selesai = selesai, pelanggaran = pelanggaran,
        rows = rows,
        akhiri_btn = akhiri_btn,
        sesi_id = sesi.id_sesi,
        sesi_aktif = sesi_aktif_js,
    );

    Html(format!("{}{}{}", layout_open("Monitor Sesi", "sesi", &sess.username), body, layout_close()))
}

// ── QR Tampil ─────────────────────────────────────────────────────────────────

#[derive(Deserialize)]
struct QrQuery { id_sesi: i64 }

async fn qr_tampil(
    State(state): State<AppState>,
    AuthPengawas(sess): AuthPengawas,
    Query(q): Query<QrQuery>,
) -> impl IntoResponse {
    let sesi = db::sesi::find_with_paket_owned(&state.db, q.id_sesi, sess.id_pengawas).await.unwrap_or(None);
    match sesi {
        None => Html(format!("{}<div class=\"alert alert-danger\">Sesi tidak ditemukan.</div>{}",
            layout_open("QR Code","sesi",&sess.username), layout_close())),
        Some(sesi) => {
            let url = db::url_peserta(&sesi.kode_ujian);
            let qr_base64 = generate_qr_base64(&url);
            let body = format!(r#"<div class="text-center py-4">
  <h4 class="mb-1">{judul}</h4>
  <p class="text-muted small mb-4">{mapel} &nbsp;·&nbsp; {durasi} menit</p>

  <!-- QR besar -->
  <div class="d-inline-block p-3 bg-white rounded shadow-lg mb-3" style="border:2px solid #dee2e6">
    <img src="data:image/png;base64,{qr}" alt="QR Code ujian"
         style="max-width:280px;width:100%;image-rendering:pixelated;display:block">
  </div>

  <!-- Kode besar -->
  <div class="font-monospace fw-bold fs-1 text-primary mb-2 letter-spacing"
       style="letter-spacing:.3em">{kode}</div>
  <div class="text-muted small mb-3">Kode ujian (input manual jika scan gagal)</div>

  <!-- Link -->
  <div class="alert alert-light border d-inline-block px-4 py-2 mb-4">
    <span class="small text-muted">Alamat ujian: </span>
    <code class="small fw-semibold user-select-all">{url}</code>
  </div>

  <p class="text-muted small">
    Pastikan perangkat peserta tersambung ke Wi-Fi yang sama dengan laptop pengawas,<br>
    lalu scan QR atau buka alamat di atas, kemudian isi NIM dan nama.
  </p>

  <div class="d-flex gap-2 justify-content-center mt-3">
    <a href="/pengawas/monitor?id_sesi={id}" class="btn btn-outline-secondary">
      <i class="bi bi-arrow-left"></i> Monitor</a>
    <button class="btn btn-outline-primary" onclick="window.print()">
      <i class="bi bi-printer"></i> Cetak</button>
  </div>
</div>
<style>
  @media print {{
    nav, .btn, p.text-muted {{ display:none!important; }}
    .col-md-10 {{ width:100%!important; margin:0!important; padding:0!important; }}
  }}
</style>"#,
                judul = db::e(&sesi.judul_ujian),
                mapel = db::e(&sesi.mata_kuliah),
                durasi = sesi.durasi,
                qr = qr_base64,
                kode = db::e(&sesi.kode_ujian),
                url = db::e(&url),
                id = sesi.id_sesi,
            );
            Html(format!("{}{}{}", layout_open("QR Ujian","sesi",&sess.username), body, layout_close()))
        }
    }
}

fn generate_qr_base64(data: &str) -> String {
    use qrcode::QrCode;
    use image::Luma;
    use base64::{Engine, engine::general_purpose::STANDARD};
    match QrCode::new(data.as_bytes()) {
        Ok(code) => {
            let img = code.render::<Luma<u8>>()
                .min_dimensions(240, 240)
                .build();
            let mut buf = std::io::Cursor::new(Vec::new());
            if img.write_to(&mut buf, image::ImageFormat::Png).is_ok() {
                return STANDARD.encode(buf.into_inner());
            }
            String::new()
        }
        Err(_) => String::new(),
    }
}
