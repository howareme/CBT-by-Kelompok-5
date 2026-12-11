use axum::{
    extract::{Query, State, Multipart},
    response::{Html, IntoResponse, Redirect},
    routing::{get},
    Form, Router,
};
use axum_extra::extract::cookie::{Key, PrivateCookieJar};
use serde::Deserialize;
use std::collections::HashMap;
use crate::{AppState, db, middleware::auth::AuthPengawas};
use base64::Engine as _;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/pengawas/dashboard", get(dashboard))
        .route("/pengawas/paket_ujian", get(paket_get).post(paket_post))
        .route("/pengawas/bank_soal", get(bank_soal))
        .route("/pengawas/soal_tambah", get(soal_tambah_get).post(soal_tambah_post))
        .route("/pengawas/soal_edit", get(soal_edit_get).post(soal_edit_post))
        .route("/pengawas/soal_hapus", get(soal_hapus))
        .route("/pengawas/soal_import", get(soal_import_get).post(soal_import_post))
        .route("/pengawas/rekap_nilai", get(rekap_nilai).post(rekap_post))
        .route("/pengawas/rekap_pdf", get(rekap_pdf))
        .route("/pengawas/analisis_butir", get(analisis_butir))
        .route("/pengawas/nilai_isian", get(nilai_isian_get).post(nilai_isian_post))
        .route("/pengawas/profil", get(profil_get).post(profil_post))
        .route("/pengawas/template-soal", get(template_soal_download))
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
    r#"  </main>
</div></div>
<script src="/static/vendor/bootstrap.js"></script>
</body></html>"#
}

// ── Dashboard ─────────────────────────────────────────────────────────────────

async fn dashboard(
    State(state): State<AppState>,
    AuthPengawas(sess): AuthPengawas,
) -> impl IntoResponse {
    let id = sess.id_pengawas;
    let pakets = db::paket::list_by_pengawas(&state.db, id).await.unwrap_or_default();
    let total_paket = pakets.len();
    let total_soal: i64 = pakets.iter().map(|p| p.jumlah_soal).sum();
    let sesi_list = db::sesi::recent_by_pengawas(&state.db, id, 5).await.unwrap_or_default();
    let sesi_aktif = sesi_list.iter().filter(|s| s.status == "aktif").count();

    let mut rows = String::new();
    for s in &sesi_list {
        let peserta_count: i64 = state.db.call({
            let id_sesi = s.id_sesi;
            move |conn| {
                let n: i64 = conn.query_row(
                    "SELECT COUNT(*) FROM peserta_ujian WHERE id_sesi=?1",
                    rusqlite::params![id_sesi], |r| r.get(0)
                )?;
                Ok(n)
            }
        }).await.unwrap_or(0);
        let status_badge = if s.status == "aktif" { "warning text-dark" } else { "secondary" };
        rows += &format!(r#"<tr>
  <td>{judul}</td><td>{mapel}</td><td>{peserta}</td>
  <td><span class="badge bg-{badge}">{status}</span></td>
  <td>{waktu}</td>
  <td><a href="/pengawas/rekap_nilai?id_sesi={id}" class="btn btn-sm btn-outline-primary">Rekap</a></td>
</tr>"#,
            judul = db::e(&s.judul_ujian),
            mapel = db::e(&s.mata_kuliah),
            peserta = peserta_count,
            badge = status_badge,
            status = s.status,
            waktu = &s.waktu_mulai[..16],
            id = s.id_sesi,
        );
    }
    if rows.is_empty() {
        rows = r#"<tr><td colspan="6" class="text-center text-muted py-3">Belum ada sesi.</td></tr>"#.to_string();
    }

    let aktif_banner = if sesi_aktif > 0 {
        r#"<div class="alert alert-warning d-flex gap-2 align-items-center">
  <i class="bi bi-exclamation-triangle-fill fs-5"></i>
  <div>Ada sesi ujian yang sedang aktif.
    <a href="/pengawas/sesi_ujian" class="alert-link">Pantau sekarang →</a>
  </div>
</div>"#.to_string()
    } else { String::new() };

    let html = format!(r#"
<h4 class="mb-4">Dashboard</h4>
<div class="row g-3 mb-4">
  <div class="col-md-4"><div class="card border-0 shadow-sm"><div class="card-body d-flex align-items-center gap-3">
    <div class="fs-2 text-primary"><i class="bi bi-collection"></i></div>
    <div><div class="fs-4 fw-bold">{total_paket}</div><div class="text-muted small">Paket Ujian</div></div>
  </div></div></div>
  <div class="col-md-4"><div class="card border-0 shadow-sm"><div class="card-body d-flex align-items-center gap-3">
    <div class="fs-2 text-success"><i class="bi bi-file-earmark-text"></i></div>
    <div><div class="fs-4 fw-bold">{total_soal}</div><div class="text-muted small">Total Soal</div></div>
  </div></div></div>
  <div class="col-md-4"><div class="card border-0 shadow-sm"><div class="card-body d-flex align-items-center gap-3">
    <div class="fs-2 text-warning"><i class="bi bi-play-circle"></i></div>
    <div><div class="fs-4 fw-bold">{sesi_aktif}</div><div class="text-muted small">Sesi Aktif</div></div>
  </div></div></div>
</div>
{aktif_banner}
<h6 class="text-muted mt-2 mb-2">Riwayat Sesi Terakhir</h6>
<div class="card border-0 shadow-sm">
  <div class="table-responsive">
    <table class="table table-hover mb-0">
      <thead class="table-light"><tr><th>Ujian</th><th>Mata Kuliah</th><th>Peserta</th><th>Status</th><th>Waktu Mulai</th><th></th></tr></thead>
      <tbody>{rows}</tbody>
    </table>
  </div>
</div>"#,
        total_paket = total_paket,
        total_soal = total_soal,
        sesi_aktif = sesi_aktif,
        aktif_banner = aktif_banner,
        rows = rows,
    );

    Html(format!("{}{}{}", layout_open("Dashboard", "dashboard", &sess.username), html, layout_close()))
}

// ── Paket Ujian ───────────────────────────────────────────────────────────────

async fn paket_get(
    State(state): State<AppState>,
    AuthPengawas(sess): AuthPengawas,
    Query(q): Query<PaketQuery>,
) -> impl IntoResponse {
    if let Some(id_paket) = q.hapus {
        return hapus_paket(&state, &sess, id_paket).await.into_response();
    }
    render_paket(&state, &sess, "", "").await.into_response()
}

async fn hapus_paket(
    state: &AppState,
    sess: &crate::middleware::session::SessionPengawas,
    id_paket: i64,
) -> Html<String> {
    match db::paket::delete(&state.db, id_paket, sess.id_pengawas).await {
        Ok(db::paket::DeleteOutcome::Deleted) => {
            render_paket(state, sess, "", "Paket dan soal di dalamnya berhasil dihapus.").await
        }
        Ok(db::paket::DeleteOutcome::NotFound) => {
            render_paket(state, sess, "Paket tidak ditemukan.", "").await
        }
        Ok(db::paket::DeleteOutcome::HasSesi) => {
            render_paket(state, sess, "Paket tidak dapat dihapus karena sudah dipakai sesi ujian; riwayat sesi tetap dipertahankan.", "").await
        }
        Err(e) => {
            tracing::error!("gagal menghapus paket {}: {}", id_paket, e);
            render_paket(state, sess, "Paket gagal dihapus karena terjadi kesalahan database.", "").await
        }
    }
}

#[derive(Deserialize)]
struct PaketQuery {
    hapus: Option<i64>,
}

#[derive(Deserialize)]
struct PaketForm {
    hapus_paket: Option<i64>,
    id_paket_edit: Option<i64>,
    judul_ujian: Option<String>,
    mata_kuliah: Option<String>,
    durasi: Option<i64>,
    acak_soal: Option<String>,
    tampilkan_kunci: Option<String>,
}

async fn paket_post(
    State(state): State<AppState>,
    AuthPengawas(sess): AuthPengawas,
    Form(form): Form<PaketForm>,
) -> impl IntoResponse {
    if let Some(id_paket) = form.hapus_paket {
        return hapus_paket(&state, &sess, id_paket).await.into_response();
    }

    let judul = form.judul_ujian.unwrap_or_default().trim().to_string();
    let mapel = form.mata_kuliah.unwrap_or_default().trim().to_string();
    let durasi = form.durasi.unwrap_or(0);
    let acak = if form.acak_soal.is_some() { 1 } else { 0 };
    let kunci = if form.tampilkan_kunci.is_some() { 1 } else { 0 };

    if judul.is_empty() || mapel.is_empty() || durasi < 1 {
        return render_paket(&state, &sess, "Semua field wajib diisi.", "").await.into_response();
    }

    if let Some(id_edit) = form.id_paket_edit {
        let _ = db::paket::update(&state.db, id_edit, sess.id_pengawas, judul, mapel, durasi, acak, kunci).await;
        render_paket(&state, &sess, "", "Paket berhasil diperbarui.").await.into_response()
    } else {
        let _ = db::paket::insert(&state.db, sess.id_pengawas, judul, mapel, durasi, acak, kunci).await;
        render_paket(&state, &sess, "", "Paket berhasil dibuat.").await.into_response()
    }
}

async fn render_paket(state: &AppState, sess: &crate::middleware::session::SessionPengawas, error: &str, success: &str) -> Html<String> {
    let pakets = db::paket::list_by_pengawas(&state.db, sess.id_pengawas).await.unwrap_or_default();

    let err_html = if !error.is_empty() { format!(r#"<div class="alert alert-danger">{}</div>"#, db::e(error)) } else { String::new() };
    let ok_html = if !success.is_empty() { format!(r#"<div class="alert alert-success">{}</div>"#, db::e(success)) } else { String::new() };

    let mut rows = String::new();
    for p in &pakets {
        let del_btn = match db::paket::has_sesi(&state.db, p.id_paket).await {
            Ok(true) => {
                r#"<span class="badge text-bg-secondary" title="Paket pernah dipakai sesi; riwayat tidak ikut dihapus.">Dipakai sesi</span>"#.to_string()
            }
            Ok(false) => {
                format!(r#"<form method="post" class="m-0" onsubmit="return confirm('Hapus paket dan semua soalnya?')">
                    <input type="hidden" name="hapus_paket" value="{}">
                    <button type="submit" class="btn btn-outline-danger btn-sm" aria-label="Hapus paket">
                      <i class="bi bi-trash"></i>
                    </button>
                  </form>"#, p.id_paket)
            }
            Err(e) => {
                tracing::error!("gagal memeriksa sesi paket {}: {}", p.id_paket, e);
                r#"<span class="badge text-bg-warning" title="Status penggunaan paket gagal diperiksa.">Tidak dapat dihapus</span>"#.to_string()
            }
        };
        let acak_badge = if p.acak_soal == 1 { r#"<span class="badge bg-info text-dark me-1">Acak</span>"# } else { "" };
        let kunci_badge = if p.tampilkan_kunci == 1 { r#"<span class="badge bg-success">Kunci</span>"# } else { "" };
        rows += &format!(r##"<tr>
  <td class="fw-semibold">{judul}</td><td>{mapel}</td><td>{durasi} mnt</td><td>{soal} soal</td>
  <td>{acak}{kunci}</td>
  <td><div class="d-flex gap-1">
    <a href="/pengawas/bank_soal?id_paket={id}" class="btn btn-xs btn-outline-primary btn-sm">Soal</a>
    <button class="btn btn-xs btn-outline-secondary btn-sm btn-edit-paket"
      data-id="{id}" data-judul="{judul_e}" data-mapel="{mapel_e}"
      data-durasi="{durasi}" data-acak="{acak_v}" data-kunci="{kunci_v}"
      data-bs-toggle="modal" data-bs-target="#modal-edit-paket"><i class="bi bi-pencil"></i></button>
    {del_btn}
  </div></td>
</tr>"##,
            judul = db::e(&p.judul_ujian),
            mapel = db::e(&p.mata_kuliah),
            durasi = p.durasi,
            soal = p.jumlah_soal,
            acak = acak_badge,
            kunci = kunci_badge,
            id = p.id_paket,
            judul_e = db::e(&p.judul_ujian),
            mapel_e = db::e(&p.mata_kuliah),
            acak_v = p.acak_soal,
            kunci_v = p.tampilkan_kunci,
            del_btn = del_btn,
        );
    }
    if rows.is_empty() {
        rows = r#"<tr><td colspan="6" class="text-center text-muted py-3">Belum ada paket.</td></tr>"#.to_string();
    }

    let body = format!(r##"
<h4 class="mb-3">Paket Ujian</h4>
{err_html}{ok_html}
<div class="row g-4">
  <div class="col-md-4">
    <div class="card border-0 shadow-sm">
      <div class="card-header bg-white fw-semibold">Buat Paket Baru</div>
      <div class="card-body">
        <form method="post">
          <div class="mb-2"><label class="form-label small">Judul Ujian</label>
            <input name="judul_ujian" class="form-control form-control-sm" required></div>
          <div class="mb-2"><label class="form-label small">Mata Kuliah</label>
            <input name="mata_kuliah" class="form-control form-control-sm" required></div>
          <div class="mb-3"><label class="form-label small">Durasi (menit)</label>
            <input name="durasi" type="number" min="1" max="300" class="form-control form-control-sm" required></div>
          <div class="mb-2">
            <div class="form-check"><input class="form-check-input" type="checkbox" name="acak_soal" id="acak">
              <label class="form-check-label small" for="acak">Acak urutan soal</label></div>
            <div class="form-check"><input class="form-check-input" type="checkbox" name="tampilkan_kunci" id="kunci">
              <label class="form-check-label small" for="kunci">Tampilkan kunci jawaban setelah ujian</label></div>
          </div>
          <button class="btn btn-primary btn-sm w-100">Buat Paket</button>
        </form>
      </div>
    </div>
  </div>
  <div class="col-md-8">
    <div class="card border-0 shadow-sm">
      <div class="table-responsive">
        <table class="table table-hover mb-0">
          <thead class="table-light"><tr><th>Judul</th><th>Mata Kuliah</th><th>Durasi</th><th>Soal</th><th>Opsi</th><th></th></tr></thead>
          <tbody>{rows}</tbody>
        </table>
      </div>
    </div>
  </div>
</div>
<!-- Modal Edit -->
<div class="modal fade" id="modal-edit-paket" tabindex="-1">
  <div class="modal-dialog"><div class="modal-content">
    <div class="modal-header"><h5 class="modal-title">Edit Paket Ujian</h5>
      <button type="button" class="btn-close" data-bs-dismiss="modal"></button></div>
    <form method="post">
      <input type="hidden" name="id_paket_edit" id="edit-id">
      <div class="modal-body">
        <div class="mb-2"><label class="form-label small">Judul</label>
          <input name="judul_ujian" id="edit-judul" class="form-control form-control-sm" required></div>
        <div class="mb-2"><label class="form-label small">Mata Kuliah</label>
          <input name="mata_kuliah" id="edit-mapel" class="form-control form-control-sm" required></div>
        <div class="mb-3"><label class="form-label small">Durasi (menit)</label>
          <input name="durasi" id="edit-durasi" type="number" min="1" max="300" class="form-control form-control-sm" required></div>
        <div class="form-check mb-1"><input class="form-check-input" type="checkbox" name="acak_soal" id="edit-acak">
          <label class="form-check-label small" for="edit-acak">Acak urutan soal</label></div>
        <div class="form-check"><input class="form-check-input" type="checkbox" name="tampilkan_kunci" id="edit-kunci">
          <label class="form-check-label small" for="edit-kunci">Tampilkan kunci jawaban</label></div>
      </div>
      <div class="modal-footer">
        <button type="button" class="btn btn-secondary" data-bs-dismiss="modal">Batal</button>
        <button type="submit" class="btn btn-primary">Simpan</button>
      </div>
    </form>
  </div></div>
</div>
<script>
document.querySelectorAll('.btn-edit-paket').forEach(btn => {{
  btn.addEventListener('click', function() {{
    document.getElementById('edit-id').value = this.dataset.id;
    document.getElementById('edit-judul').value = this.dataset.judul;
    document.getElementById('edit-mapel').value = this.dataset.mapel;
    document.getElementById('edit-durasi').value = this.dataset.durasi;
    document.getElementById('edit-acak').checked = this.dataset.acak === '1';
    document.getElementById('edit-kunci').checked = this.dataset.kunci === '1';
  }});
}});
</script>"##,
        err_html = err_html,
        ok_html = ok_html,
        rows = rows,
    );

    Html(format!("{}{}{}", layout_open("Paket Ujian", "paket", &sess.username), body, layout_close()))
}

// ── Bank Soal ─────────────────────────────────────────────────────────────────

#[derive(Deserialize)]
struct BankQuery {
    id_paket: Option<i64>,
    hapus: Option<i64>,
}

async fn bank_soal(
    State(state): State<AppState>,
    AuthPengawas(sess): AuthPengawas,
    Query(q): Query<BankQuery>,
) -> impl IntoResponse {
    let pakets = db::paket::list_by_pengawas(&state.db, sess.id_pengawas).await.unwrap_or_default();
    let id_paket = q.id_paket.unwrap_or_else(|| pakets.first().map(|p| p.id_paket).unwrap_or(0));

    // Handle hapus
    if let Some(id_soal) = q.hapus {
        if id_paket > 0 {
            let _ = db::soal::delete(&state.db, id_soal).await;
            let _ = db::sync_jumlah_soal(&state.db, id_paket).await;
        }
    }

    let soal_list = if id_paket > 0 {
        db::soal::list_by_paket(&state.db, id_paket).await.unwrap_or_default()
    } else {
        vec![]
    };
    let paket_aktif = db::paket::find_owned(&state.db, id_paket, sess.id_pengawas).await.unwrap_or(None);

    let mut paket_sidebar = String::new();
    for pk in &pakets {
        let active = if pk.id_paket == id_paket { "active" } else { "" };
        paket_sidebar += &format!(
            r#"<a href="/pengawas/bank_soal?id_paket={}" class="list-group-item list-group-item-action {}">
  <div class="fw-semibold small">{}</div>
  <div class="text-muted" style="font-size:.75rem">{} · {} soal</div>
</a>"#,
            pk.id_paket, active,
            db::e(&pk.judul_ujian), db::e(&pk.mata_kuliah), pk.jumlah_soal
        );
    }

    let content = if paket_aktif.is_none() {
        r#"<div class="alert alert-info">Pilih paket ujian untuk melihat soal.</div>"#.to_string()
    } else {
        let pak = paket_aktif.as_ref().unwrap();
        let mut soal_items = String::new();
        for (i, s) in soal_list.iter().enumerate() {
            let jenis_label = match s.jenis.as_str() {
                "pg" => "PG", "bs" => "B/S", "isian" => "Isian",
                "pgk" => "PGK", "uraian" => "Uraian",
                _ => "?",
            };
            let poin_fmt = format!("{:.2}", s.poin).replace('.', ",");
            soal_items += &format!(r#"<div class="card border-0 shadow-sm mb-2">
  <div class="card-body">
    <div class="d-flex justify-content-between">
      <div class="fw-semibold mb-2">{}. {}
        <span class="badge text-bg-info ms-1">{}</span>
        <span class="badge text-bg-warning ms-1">{} poin</span>
      </div>
      <div class="d-flex gap-1 ms-3 flex-shrink-0">
        <a href="/pengawas/soal_edit?id_soal={}" class="btn btn-sm btn-outline-primary"><i class="bi bi-pencil"></i></a>
        <a href="/pengawas/soal_hapus?id_soal={}&id_paket={}" class="btn btn-sm btn-outline-danger"
           onclick="return confirm('Hapus soal ini?')">&times;</a>
      </div>
    </div>
  </div>
</div>"#,
                i + 1, db::e(&s.teks_soal), jenis_label, poin_fmt,
                s.id_soal, s.id_soal, id_paket
            );
        }
        if soal_items.is_empty() {
            soal_items = r#"<div class="text-center py-5 text-muted"><i class="bi bi-file-earmark-text fs-1"></i><br>Belum ada soal.</div>"#.to_string();
        }
        format!(r#"<div class="card border-0 shadow-sm mb-3">
  <div class="card-body d-flex justify-content-between align-items-center">
    <div><span class="fw-semibold">{judul}</span>
      <span class="text-muted small ms-2">{n}/{max} soal</span></div>
    <div class="d-flex gap-2">
      <a href="/pengawas/soal_tambah?id_paket={id}" class="btn btn-sm btn-primary"><i class="bi bi-plus-lg"></i> Tambah Manual</a>
      <a href="/pengawas/soal_import?id_paket={id}" class="btn btn-sm btn-outline-secondary"><i class="bi bi-upload"></i> Upload DOCX</a>
    </div>
  </div>
</div>
{soal_items}"#,
            judul = db::e(&pak.judul_ujian),
            n = soal_list.len(),
            max = 256,
            id = id_paket,
            soal_items = soal_items,
        )
    };

    let body = format!(r#"<div class="d-flex justify-content-between align-items-center mb-3">
  <h4 class="mb-0">Bank Soal</h4>
</div>
<div class="row g-3">
  <div class="col-md-3">
    <div class="card border-0 shadow-sm">
      <div class="card-header bg-white fw-semibold small">Pilih Paket</div>
      <div class="list-group list-group-flush">{sidebar}</div>
      <div class="card-footer bg-white">
        <a href="/pengawas/paket_ujian" class="btn btn-sm btn-outline-primary w-100">Kelola Paket</a>
      </div>
    </div>
  </div>
  <div class="col-md-9">{content}</div>
</div>"#,
        sidebar = paket_sidebar,
        content = content,
    );

    Html(format!("{}{}{}", layout_open("Bank Soal", "bank", &sess.username), body, layout_close()))
}

// ── Soal Tambah ───────────────────────────────────────────────────────────────

#[derive(Deserialize)]
struct SoalTambahQuery { id_paket: i64 }

async fn soal_tambah_get(
    AuthPengawas(sess): AuthPengawas,
    State(state): State<AppState>,
    Query(q): Query<SoalTambahQuery>,
) -> impl IntoResponse {
    let paket = db::paket::find_owned(&state.db, q.id_paket, sess.id_pengawas).await.unwrap_or(None);
    if paket.is_none() {
        return Html(format!("{}<div class=\"alert alert-danger\">Paket tidak ditemukan.</div>{}",
            layout_open("Tambah Soal","bank",&sess.username), layout_close()));
    }
    let paket = paket.unwrap();
    Html(format!("{}{}{}", layout_open("Tambah Soal","bank",&sess.username),
        soal_form_html(q.id_paket, &paket.judul_ujian, None, None, "", ""),
        layout_close()))
}

async fn soal_tambah_post(
    AuthPengawas(sess): AuthPengawas,
    State(state): State<AppState>,
    mut multipart: Multipart,
) -> impl IntoResponse {
    let fields = collect_multipart(&mut multipart).await;
    let id_paket: i64 = fields.get("id_paket").and_then(|v| v.parse().ok()).unwrap_or(0);

    let paket = db::paket::find_owned(&state.db, id_paket, sess.id_pengawas).await.unwrap_or(None);
    if paket.is_none() {
        return Redirect::to("/pengawas/bank_soal").into_response();
    }
    let paket = paket.unwrap();

    if let Err(e) = process_soal_form(&state, &fields, id_paket, None).await {
        return Html(format!("{}{}{}", layout_open("Tambah Soal","bank",&sess.username),
            soal_form_html(id_paket, &paket.judul_ujian, None, Some(&fields), &e, ""),
            layout_close())).into_response();
    }
    Redirect::to(&format!("/pengawas/bank_soal?id_paket={}", id_paket)).into_response()
}

#[derive(Deserialize)]
struct SoalEditQuery { id_soal: i64 }

async fn soal_edit_get(
    AuthPengawas(sess): AuthPengawas,
    State(state): State<AppState>,
    Query(q): Query<SoalEditQuery>,
) -> impl IntoResponse {
    let soal = db::soal::find(&state.db, q.id_soal).await.unwrap_or(None);
    match soal {
        None => Html(format!("{}<div class=\"alert alert-danger\">Soal tidak ditemukan.</div>{}",
            layout_open("Edit Soal","bank",&sess.username), layout_close())),
        Some(s) => {
            let paket = db::paket::find_owned(&state.db, s.id_paket, sess.id_pengawas).await.unwrap_or(None);
            if paket.is_none() {
                return Html(format!("{}<div class=\"alert alert-danger\">Akses ditolak.</div>{}",
                    layout_open("Edit Soal","bank",&sess.username), layout_close()));
            }
            let paket = paket.unwrap();
            let mut form_values = HashMap::new();
            if matches!(s.jenis.as_str(), "pg" | "pgk") {
                match db::soal::list_pilihan(&state.db, s.id_soal).await {
                    Ok(pilihan) => {
                        let mut label_map = HashMap::new();
                        for (i, option) in pilihan.iter().enumerate() {
                            form_values.insert(format!("opsi_text_{i}"), option.teks.clone());
                            let stored_label = crate::models::soal::label_pilihan(
                                option.urutan_benar.saturating_sub(1).max(0) as usize,
                            );
                            label_map.insert(stored_label, crate::models::soal::label_pilihan(i));
                        }
                        if s.jenis == "pg" {
                            if let Some(key) = s.kunci_jawaban.as_deref().and_then(|key| label_map.get(key)) {
                                form_values.insert("kunci_jawaban".to_string(), key.clone());
                            }
                        } else if s.jenis == "pgk" {
                            let keys = s.kunci_teks.as_deref().unwrap_or("").split(',')
                                .filter_map(|key| label_map.get(key.trim()).cloned())
                                .collect::<Vec<_>>().join(",");
                            form_values.insert("kunci_multi".to_string(), keys);
                        }
                    }
                    Err(e) => {
                        tracing::error!("gagal memuat opsi soal {}: {}", s.id_soal, e);
                        return Html(format!("{}<div class=\"alert alert-danger\">Gagal memuat pilihan jawaban.</div>{}",
                            layout_open("Edit Soal","bank",&sess.username), layout_close()));
                    }
                }
            }
            Html(format!("{}{}{}", layout_open("Edit Soal","bank",&sess.username),
                soal_form_html(s.id_paket, &paket.judul_ujian, Some(&s), Some(&form_values), "", ""),
                layout_close()))
        }
    }
}

async fn soal_edit_post(
    AuthPengawas(sess): AuthPengawas,
    State(state): State<AppState>,
    mut multipart: Multipart,
) -> impl IntoResponse {
    let fields = collect_multipart(&mut multipart).await;
    let id_soal: i64 = fields.get("id_soal_edit").and_then(|v| v.parse().ok()).unwrap_or(0);
    let soal = db::soal::find(&state.db, id_soal).await.unwrap_or(None);
    if soal.is_none() {
        return Redirect::to("/pengawas/bank_soal").into_response();
    }
    let soal = soal.unwrap();
    let paket = db::paket::find_owned(&state.db, soal.id_paket, sess.id_pengawas).await.unwrap_or(None);
    if paket.is_none() {
        return Redirect::to("/pengawas/bank_soal").into_response();
    }
    let paket = paket.unwrap();
    if let Err(e) = process_soal_form(&state, &fields, soal.id_paket, Some(id_soal)).await {
        return Html(format!("{}{}{}", layout_open("Edit Soal","bank",&sess.username),
            soal_form_html(soal.id_paket, &paket.judul_ujian, Some(&soal), Some(&fields), &e, ""),
            layout_close())).into_response();
    }
    Redirect::to(&format!("/pengawas/bank_soal?id_paket={}", soal.id_paket)).into_response()
}

async fn soal_hapus(
    AuthPengawas(sess): AuthPengawas,
    State(state): State<AppState>,
    Query(q): Query<SoalEditQuery>,
) -> impl IntoResponse {
    let soal = db::soal::find(&state.db, q.id_soal).await.unwrap_or(None);
    if let Some(s) = soal {
        let paket = db::paket::find_owned(&state.db, s.id_paket, sess.id_pengawas).await.unwrap_or(None);
        if paket.is_some() {
            let id_paket = s.id_paket;
            let _ = db::soal::delete(&state.db, q.id_soal).await;
            let _ = db::sync_jumlah_soal(&state.db, id_paket).await;
            return Redirect::to(&format!("/pengawas/bank_soal?id_paket={}", id_paket)).into_response();
        }
    }
    Redirect::to("/pengawas/bank_soal").into_response()
}

async fn collect_multipart(multipart: &mut Multipart) -> HashMap<String, String> {
    let mut map: HashMap<String, String> = HashMap::new();
    while let Ok(Some(field)) = multipart.next_field().await {
        let name = field.name().unwrap_or("").to_string();
        if let Ok(text) = field.text().await {
            if name.ends_with("[]") {
                let key = name.trim_end_matches("[]").to_string();
                if let Some(entry) = map.get_mut(&key) {
                    entry.push(if name == "item[]" { '\n' } else { ',' });
                    entry.push_str(&text);
                } else {
                    map.insert(key, text);
                }
            } else {
                map.insert(name, text);
            }
        }
    }
    map
}

async fn process_soal_form(
    state: &AppState,
    fields: &HashMap<String, String>,
    id_paket: i64,
    id_soal_edit: Option<i64>,
) -> Result<(), String> {
    let teks = fields.get("teks_soal").map(|s| s.trim().to_string()).unwrap_or_default();
    if teks.is_empty() { return Err("Teks soal wajib diisi.".to_string()); }

    let jenis = fields.get("jenis").map(|s| s.as_str()).unwrap_or("pg");
    let valid_jenis = ["pg","bs","isian","pgk","uraian"];
    if !valid_jenis.contains(&jenis) { return Err("Jenis soal tidak valid.".to_string()); }

    let poin: f64 = fields.get("poin")
        .and_then(|v| v.replace(',', ".").parse().ok())
        .ok_or_else(|| "Poin harus berupa angka antara 0.01 dan 999.".to_string())?;
    if poin <= 0.0 || poin > 999.0 { return Err("Poin harus antara 0.01 dan 999.".to_string()); }

    let mut opsi_fields: Vec<(usize, String)> = fields.iter()
        .filter_map(|(name, value)| {
            let index = name.strip_prefix("opsi_text_")?.parse::<usize>().ok()?;
            Some((index, value.trim().to_string()))
        })
        .collect();
    opsi_fields.sort_by_key(|(index, _)| *index);
    while opsi_fields.last().map(|(_, value)| value.is_empty()).unwrap_or(false) {
        opsi_fields.pop();
    }
    if opsi_fields.iter().any(|(_, value)| value.is_empty()) {
        return Err("Isi atau hapus opsi yang berada di antara pilihan lain.".to_string());
    }
    let pilihan: Vec<String> = opsi_fields.into_iter().map(|(_, value)| value).collect();
    let opsi_a = pilihan.get(0).cloned().unwrap_or_default();
    let opsi_b = pilihan.get(1).cloned().unwrap_or_default();
    let opsi_c = pilihan.get(2).cloned().unwrap_or_default();
    let opsi_d = pilihan.get(3).cloned().unwrap_or_default();
    let opsi_e = pilihan.get(4).cloned().unwrap_or_default();
    let labels: Vec<String> = (0..pilihan.len())
        .map(crate::models::soal::label_pilihan)
        .collect();
    let kunci_field = if jenis == "bs" { "kunci_bs" } else { "kunci_jawaban" };
    let kunci_raw = fields.get(kunci_field).map(|s| s.trim().to_uppercase()).unwrap_or_default();
    let kunci_teks = if jenis == "uraian" {
        fields.get("kunci_uraian")
    } else {
        fields.get("kunci_teks")
    }.map(|s| s.trim().to_string()).unwrap_or_default();
    let multi = fields.get("kunci_multi").map(|s| s.to_uppercase()).unwrap_or_default();

    let (kunci, kunci_t, oa, ob) = match jenis {
        "pg" => {
            if pilihan.len() < 2 { return Err("Pilihan ganda minimal membutuhkan dua opsi.".to_string()); }
            if !labels.iter().any(|label| label == &kunci_raw) { return Err("Kunci pilihan ganda tidak valid.".to_string()); }
            (kunci_raw, String::new(), opsi_a, opsi_b)
        }
        "bs" => {
            if !["B","S"].contains(&kunci_raw.as_str()) { return Err("Kunci Benar/Salah wajib dipilih.".to_string()); }
            (kunci_raw, String::new(), "Benar".to_string(), "Salah".to_string())
        }
        "isian" => {
            if kunci_teks.is_empty() { return Err("Kunci isian wajib diisi.".to_string()); }
            ("I".to_string(), kunci_teks.clone(), opsi_a, opsi_b)
        }
        "pgk" => {
            if pilihan.len() < 2 { return Err("PG kompleks minimal membutuhkan dua opsi.".to_string()); }
            let keys: Vec<&str> = multi.split(',').map(str::trim).filter(|key| !key.is_empty()).collect();
            if keys.is_empty() { return Err("Centang minimal satu jawaban benar.".to_string()); }
            if keys.iter().any(|key| !labels.iter().any(|label| label == key))
                || keys.iter().collect::<std::collections::HashSet<_>>().len() != keys.len()
            {
                return Err("Pilihan kunci PG kompleks tidak valid.".to_string());
            }
            ("M".to_string(), keys.join(","), opsi_a, opsi_b)
        }
        "uraian" => {
            if kunci_teks.is_empty() { return Err("Kunci/rubrik uraian wajib diisi.".to_string()); }
            ("U".to_string(), kunci_teks.clone(), opsi_a, opsi_b)
        }
        _ => return Err("Jenis tidak valid.".to_string()),
    };

    db::soal::save_form(
        &state.db, id_paket, id_soal_edit, jenis.to_string(), teks, oa, ob, opsi_c, opsi_d, opsi_e,
        kunci, kunci_t, poin, pilihan,
    ).await.map_err(|e| e.to_string())?;

    Ok(())
}

fn soal_form_html(
    id_paket: i64,
    judul: &str,
    soal: Option<&crate::models::soal::Soal>,
    posted: Option<&HashMap<String, String>>,
    error: &str,
    success: &str,
) -> String {
    let err_html = if !error.is_empty() { format!(r#"<div class="alert alert-danger">{}</div>"#, db::e(error)) } else { String::new() };
    let ok_html = if !success.is_empty() { format!(r#"<div class="alert alert-success">{}</div>"#, db::e(success)) } else { String::new() };

    let (id_soal_field, back_link, title) = if let Some(s) = soal {
        (format!(r#"<input type="hidden" name="id_soal_edit" value="{}">"#, s.id_soal),
         format!("/pengawas/bank_soal?id_paket={}", s.id_paket),
         "Edit Soal")
    } else {
        (String::new(), format!("/pengawas/bank_soal?id_paket={}", id_paket), "Tambah Soal")
    };

    let cur_jenis = posted.and_then(|fields| fields.get("jenis").map(String::as_str))
        .or_else(|| soal.map(|s| s.jenis.as_str())).unwrap_or("pg");
    let teks = posted.and_then(|fields| fields.get("teks_soal"))
        .map(|value| db::e(value))
        .or_else(|| soal.map(|s| db::e(&s.teks_soal)))
        .unwrap_or_default();
    let poin = posted.and_then(|fields| fields.get("poin").map(|value| db::e(value)))
        .or_else(|| soal.map(|s| format!("{:.2}", s.poin)))
        .unwrap_or_else(|| "1.00".to_string());

    let jenis_opts: &[(&str, &str)] = &[
        ("pg","Pilihan Ganda"),("bs","Benar / Salah"),("isian","Isian Singkat"),
        ("pgk","PG Kompleks"),("uraian","Uraian"),
    ];
    let mut jenis_select = String::new();
    for (v, label) in jenis_opts {
        let sel = if *v == cur_jenis { " selected" } else { "" };
        jenis_select += &format!(r#"<option value="{v}"{sel}>{label}</option>"#, v = v, label = label, sel = sel);
    }

    let kunci_field = if cur_jenis == "bs" { "kunci_bs" } else { "kunci_jawaban" };
    let kunci_jawaban = posted.and_then(|fields| fields.get(kunci_field).map(String::as_str))
        .or_else(|| soal.and_then(|s| s.kunci_jawaban.as_deref())).unwrap_or("");
    let kunci_multi: Vec<&str> = posted.and_then(|fields| fields.get("kunci_multi").map(String::as_str))
        .or_else(|| if cur_jenis == "pgk" { soal.and_then(|s| s.kunci_teks.as_deref()) } else { None })
        .unwrap_or("").split(',').map(str::trim).collect();

    let mut option_values: Vec<(usize, String)> = posted.into_iter().flat_map(|fields| fields.iter())
        .filter_map(|(name, value)| {
            let index = name.strip_prefix("opsi_text_")?.parse::<usize>().ok()?;
            Some((index, value.clone()))
        })
        .collect();
    option_values.sort_by_key(|(index, _)| *index);
    if option_values.is_empty() {
        if let Some(s) = soal {
            option_values = [
                s.opsi_a.as_deref(), s.opsi_b.as_deref(), s.opsi_c.as_deref(),
                s.opsi_d.as_deref(), s.opsi_e.as_deref(),
            ].iter().enumerate()
                .filter_map(|(index, value)| value.filter(|value| !value.trim().is_empty())
                    .map(|value| (index, value.to_string())))
                .collect();
        }
    }
    while option_values.len() < 2 {
        option_values.push((option_values.len(), String::new()));
    }

    let opsi_rows: String = option_values.iter().enumerate().map(|(index, (_, value))| {
        let label = crate::models::soal::label_pilihan(index);
        let checked_pg = if kunci_jawaban == label { " checked" } else { "" };
        let checked_pgk = if kunci_multi.contains(&label.as_str()) { " checked" } else { "" };
        format!(r#"<div class="option-row border rounded p-2 mb-2">
  <div class="d-flex align-items-center gap-2">
    <span class="option-label fw-bold">{label}.</span>
    <input name="opsi_text_{index}" class="form-control form-control-sm option-text" value="{value}" aria-label="Teks opsi {label}">
  </div>
  <div class="d-flex align-items-center gap-3 mt-2">
    <label class="pg-key form-check-label small"><input class="form-check-input me-1" type="radio" name="kunci_jawaban" value="{label}"{checked_pg}> Jadikan kunci</label>
    <label class="pgk-key form-check-label small"><input class="form-check-input me-1" type="checkbox" name="kunci_multi[]" value="{label}"{checked_pgk}> Tandai jawaban benar</label>
    <button type="button" class="btn btn-sm btn-outline-danger ms-auto remove-option">Hapus opsi</button>
  </div>
</div>"#,
            label=label, index=index, value=db::e(value), checked_pg=checked_pg, checked_pgk=checked_pgk)
    }).collect();

    let kunci_isian = posted.and_then(|fields| fields.get("kunci_teks").map(String::as_str))
        .or_else(|| soal.and_then(|s| s.kunci_teks.as_deref()))
        .map(db::e).unwrap_or_default();
    let kunci_uraian = posted.and_then(|fields| fields.get("kunci_uraian").map(String::as_str))
        .or_else(|| soal.and_then(|s| s.kunci_teks.as_deref()))
        .map(db::e).unwrap_or_default();
    format!(r#"
<div class="d-flex align-items-center gap-2 mb-3">
  <a href="{back_link}" class="btn btn-sm btn-outline-secondary"><i class="bi bi-arrow-left"></i></a>
  <h5 class="mb-0">{title} — {judul}</h5>
</div>
{err_html}{ok_html}
<div class="card border-0 shadow-sm" style="max-width:760px">
  <div class="card-body p-4">
    <form method="post" enctype="multipart/form-data" id="form-soal">
      <input type="hidden" name="id_paket" value="{id_paket}">
      {id_soal_field}
      <div class="mb-3">
        <label class="form-label fw-semibold">Jenis Soal *</label>
        <select name="jenis" id="jenis" class="form-select" onchange="tampilJenis()">
          {jenis_select}
        </select>
      </div>
      <div class="mb-3">
        <label class="form-label fw-semibold">Teks Soal *</label>
        <textarea name="teks_soal" class="form-control" rows="3" required>{teks}</textarea>
      </div>
      <div id="blok-pilihan" class="mb-4">
        <label class="form-label fw-semibold">Pilihan Jawaban *</label>
        <div id="option-list">{opsi_rows}</div>
        <button type="button" class="btn btn-sm btn-outline-primary" id="add-option">Tambah opsi</button>
        <div class="form-text">Minimal dua opsi. PG: pilih satu kunci. PG kompleks: centang semua jawaban benar.</div>
      </div>
      <div id="blok-bs" class="mb-4" style="display:none">
        <label class="form-label fw-semibold">Kunci Jawaban *</label>
        <div class="d-flex gap-3">
          {bs_radios}
        </div>
      </div>
      <div id="blok-isian" class="mb-4" style="display:none">
        <label class="form-label fw-semibold">Kunci Jawaban *</label>
        <textarea name="kunci_teks" class="form-control" rows="2">{kunci_isian}</textarea>
      </div>
      <div id="blok-uraian" class="mb-4" style="display:none">
        <label class="form-label fw-semibold">Kunci / Rubrik *</label>
        <textarea name="kunci_uraian" class="form-control" rows="4">{kunci_uraian}</textarea>
      </div>
      <div class="mb-4">
        <label class="form-label fw-semibold">Poin Soal *</label>
        <input type="number" name="poin" class="form-control" style="max-width:140px"
               min="0.01" max="999" step="0.01" required value="{poin}">
      </div>
      <div class="d-flex gap-2">
        <button type="submit" class="btn btn-primary">Simpan</button>
        <a href="{back_link}" class="btn btn-outline-secondary">Batal</a>
      </div>
    </form>
  </div>
</div>
<script>
function labelOpsi(index) {{
  let value = index + 1;
  let label = '';
  while (value > 0) {{
    const digit = (value - 1) % 26;
    label = String.fromCharCode(65 + digit) + label;
    value = Math.floor((value - 1) / 26);
  }}
  return label;
}}
function perbaruiOpsi() {{
  document.querySelectorAll('#option-list .option-row').forEach((row, index) => {{
    const label = labelOpsi(index);
    row.querySelector('.option-label').textContent = label + '.';
    row.querySelector('.option-text').name = `opsi_text_${{index}}`;
    row.querySelector('.option-text').setAttribute('aria-label', `Teks opsi ${{label}}`);
    row.querySelector('.pg-key input').value = label;
    row.querySelector('.pgk-key input').value = label;
  }});
}}
function tambahOpsi() {{
  const row = document.createElement('div');
  row.className = 'option-row border rounded p-2 mb-2';
  row.innerHTML = `<div class="d-flex align-items-center gap-2">
    <span class="option-label fw-bold"></span>
    <input class="form-control form-control-sm option-text" value="">
  </div>
  <div class="d-flex align-items-center gap-3 mt-2">
    <label class="pg-key form-check-label small"><input class="form-check-input me-1" type="radio" name="kunci_jawaban"> Jadikan kunci</label>
    <label class="pgk-key form-check-label small"><input class="form-check-input me-1" type="checkbox" name="kunci_multi[]"> Tandai jawaban benar</label>
    <button type="button" class="btn btn-sm btn-outline-danger ms-auto remove-option">Hapus opsi</button>
  </div>`;
  document.getElementById('option-list').appendChild(row);
  perbaruiOpsi();
}}
document.getElementById('add-option').addEventListener('click', tambahOpsi);
document.getElementById('option-list').addEventListener('click', event => {{
  if (!event.target.closest('.remove-option')) return;
  const rows = document.querySelectorAll('#option-list .option-row');
  if (rows.length <= 2) return;
  event.target.closest('.option-row').remove();
  perbaruiOpsi();
}});
function tampilJenis() {{
  const j = document.getElementById('jenis').value;
  const show = {{ pg:['blok-pilihan'], pgk:['blok-pilihan'], bs:['blok-bs'],
                  isian:['blok-isian'], uraian:['blok-uraian'] }};
  document.querySelectorAll('[id^="blok-"]').forEach(el => el.style.display = 'none');
  (show[j] || []).forEach(id => document.getElementById(id).style.display = '');
  document.querySelectorAll('.pg-key').forEach(label => label.style.display = j === 'pg' ? '' : 'none');
  document.querySelectorAll('.pgk-key').forEach(label => label.style.display = j === 'pgk' ? '' : 'none');
  document.querySelectorAll('.pg-key input').forEach(input => input.disabled = j !== 'pg');
  document.querySelectorAll('.pgk-key input').forEach(input => input.disabled = j !== 'pgk');
}}
perbaruiOpsi();
tampilJenis();
</script>"#,
        back_link = back_link,
        title = title,
        judul = db::e(judul),
        err_html = err_html,
        ok_html = ok_html,
        id_paket = id_paket,
        id_soal_field = id_soal_field,
        jenis_select = jenis_select,
        teks = teks,
        opsi_rows = opsi_rows,
        bs_radios = [("B", "Benar"), ("S", "Salah")].iter().map(|(key, label)| {
            let checked = if kunci_jawaban == *key { " checked" } else { "" };
            format!(r#"<div class="form-check"><input class="form-check-input" type="radio" name="kunci_bs" value="{key}" id="bs{key}"{checked}>
<label class="form-check-label" for="bs{key}">{label}</label></div>"#, key = key, label = label, checked = checked)
        }).collect::<String>(),
        kunci_isian = kunci_isian,
        kunci_uraian = kunci_uraian,
        poin = poin,
    )
}

#[cfg(test)]
mod soal_form_tests {
    use super::*;

    #[test]
    fn validation_error_preserves_manual_question_values() {
        let fields = HashMap::from([
            ("jenis".to_string(), "isian".to_string()),
            ("teks_soal".to_string(), "Ibu kota <Indonesia>".to_string()),
            ("kunci_teks".to_string(), "Jakarta".to_string()),
            ("poin".to_string(), "2.5".to_string()),
        ]);
        let html = soal_form_html(1, "Ujian", None, Some(&fields), "validasi gagal", "");

        assert!(html.contains("Ibu kota &lt;Indonesia&gt;"));
        assert!(html.contains("value=\"2.5\""));
        assert!(html.contains("textarea name=\"kunci_teks\""));
        assert!(html.contains(">Jakarta</textarea>"));
        assert!(html.contains("textarea name=\"kunci_uraian\""));
    }

    #[test]
    fn complex_question_form_supports_unlimited_options_and_inline_answer_keys() {
        let mut fields = HashMap::from([
            ("jenis".to_string(), "pgk".to_string()),
            ("teks_soal".to_string(), "Pilih semua".to_string()),
            ("kunci_multi".to_string(), "A,F".to_string()),
            ("poin".to_string(), "1".to_string()),
        ]);
        for index in 0..6 {
            fields.insert(format!("opsi_text_{index}"), format!("Opsi {}", index + 1));
        }

        let html = soal_form_html(1, "Ujian", None, Some(&fields), "", "");

        assert!(html.contains("name=\"opsi_text_5\""));
        assert!(html.contains("value=\"F\" checked"));
        assert!(html.contains("value=\"A\" checked"));
        assert!(html.contains("Tandai jawaban benar"));
        assert!(!html.contains("Menjodohkan"));
        assert!(!html.contains("Urutkan"));
    }

    #[test]
    fn pdf_export_has_valid_cross_reference_table() {
        let pdf = assemble_pdf(vec![b"BT /F1 8 Tf 42 800 Td (Rekap) Tj ET\n".to_vec()]);
        let text = std::str::from_utf8(&pdf).unwrap();
        let xref_offset = text.rsplit_once("startxref\n").unwrap().1
            .split_whitespace().next().unwrap().parse::<usize>().unwrap();

        assert!(text.starts_with("%PDF-1.4\n"));
        assert!(text.ends_with("%%EOF\n"));
        assert!(text[xref_offset..].starts_with("xref\n"));
        assert!(text.contains("/Type /Catalog"));
    }
}

// ── Rekap Nilai ───────────────────────────────────────────────────────────────

#[derive(Deserialize)]
struct RekapQuery {
    id_sesi: Option<i64>,
    hapus: Option<i64>,
}

#[derive(Deserialize)]
struct RekapForm {
    hapus_sesi: Option<String>,
}

async fn rekap_pdf(
    State(state): State<AppState>,
    AuthPengawas(sess): AuthPengawas,
    Query(q): Query<RekapQuery>,
) -> impl IntoResponse {
    let Some(id_sesi) = q.id_sesi else {
        return Redirect::to("/pengawas/rekap_nilai").into_response();
    };
    let sesi = match db::sesi::find_with_paket_owned(&state.db, id_sesi, sess.id_pengawas).await {
        Ok(Some(sesi)) => sesi,
        Ok(None) => return (axum::http::StatusCode::NOT_FOUND, "Sesi tidak ditemukan.").into_response(),
        Err(e) => {
            tracing::error!("gagal memuat sesi {} untuk PDF: {}", id_sesi, e);
            return (axum::http::StatusCode::INTERNAL_SERVER_ERROR, "Gagal memuat rekap.").into_response();
        }
    };
    let rekap = match db::hasil::list_by_sesi(&state.db, id_sesi).await {
        Ok(rekap) => rekap,
        Err(e) => {
            tracing::error!("gagal memuat hasil sesi {} untuk PDF: {}", id_sesi, e);
            return (axum::http::StatusCode::INTERNAL_SERVER_ERROR, "Gagal memuat rekap.").into_response();
        }
    };
    (
        [
            ("Content-Type", "application/pdf"),
            ("Content-Disposition", "attachment; filename=\"rekap_nilai.pdf\""),
            ("Cache-Control", "no-store"),
        ],
        build_rekap_pdf(&sesi, &rekap),
    ).into_response()
}

async fn rekap_nilai(
    State(state): State<AppState>,
    AuthPengawas(sess): AuthPengawas,
    Query(q): Query<RekapQuery>,
) -> impl IntoResponse {
    if q.hapus.is_some() {
        // After delete redirect shows success
        return render_rekap_list(&state, &sess, true).await.into_response();
    }

    match q.id_sesi {
        None => render_rekap_list(&state, &sess, false).await.into_response(),
        Some(id_sesi) => {
            let sesi = db::sesi::find_with_paket_owned(&state.db, id_sesi, sess.id_pengawas).await.unwrap_or(None);
            match sesi {
                None => render_rekap_list(&state, &sess, false).await.into_response(),
                Some(sesi) => render_rekap_detail(&state, &sess, &sesi, "").await.into_response(),
            }
        }
    }
}

async fn rekap_post(
    State(state): State<AppState>,
    AuthPengawas(sess): AuthPengawas,
    Query(q): Query<RekapQuery>,
    Form(form): Form<RekapForm>,
) -> impl IntoResponse {
    if form.hapus_sesi.is_some() {
        if let Some(id_sesi) = q.id_sesi {
            let _ = db::peserta::delete_by_sesi(&state.db, id_sesi).await;
            let _ = db::sesi::delete(&state.db, id_sesi, sess.id_pengawas).await;
        }
        return Redirect::to("/pengawas/rekap_nilai?hapus=1").into_response();
    }
    Redirect::to("/pengawas/rekap_nilai").into_response()
}

async fn render_rekap_list(state: &AppState, sess: &crate::middleware::session::SessionPengawas, hapus_ok: bool) -> Html<String> {
    let sesi_list = db::sesi::list_all_by_pengawas(&state.db, sess.id_pengawas).await.unwrap_or_default();
    let hapus_banner = if hapus_ok { r#"<div class="alert alert-success">Sesi dan seluruh datanya berhasil dihapus.</div>"# } else { "" };
    let mut items = String::new();
    for s in &sesi_list {
        items += &format!(
            r#"<a href="/pengawas/rekap_nilai?id_sesi={}" class="list-group-item list-group-item-action">
  <span class="font-monospace fw-bold me-2">{}</span>{} · {}</a>"#,
            s.id_sesi, db::e(&s.kode_ujian), db::e(&s.judul_ujian), &s.waktu_mulai[..16]
        );
    }
    if items.is_empty() {
        items = r#"<div class="list-group-item text-muted">Belum ada sesi.</div>"#.to_string();
    }
    let body = format!(r#"<h4 class="mb-3">Rekap Nilai</h4>{hapus}<div class="list-group" style="max-width:500px">{items}</div>"#,
        hapus = hapus_banner, items = items);
    Html(format!("{}{}{}", layout_open("Rekap Nilai", "rekap", &sess.username), body, layout_close()))
}

async fn render_rekap_detail(
    state: &AppState,
    sess: &crate::middleware::session::SessionPengawas,
    sesi: &crate::models::sesi::SesiWithPaket,
    _msg: &str,
) -> Html<String> {
    let rekap = db::hasil::list_by_sesi(&state.db, sesi.id_sesi).await.unwrap_or_default();
    let total_peserta = rekap.len();
    let nilai_rata = if total_peserta > 0 {
        rekap.iter().map(|row| row["nilai"].as_f64().unwrap_or(0.0)).sum::<f64>() / total_peserta as f64
    } else {
        0.0
    };
    let menunggu = rekap.iter().map(|row| row["menunggu_penilaian"].as_i64().unwrap_or(0)).sum::<i64>();
    let mut rows = String::new();
    for (i, r) in rekap.iter().enumerate() {
        let nim = r["nim"].as_str().unwrap_or("");
        let nama = r["nama"].as_str().unwrap_or("");
        let benar = r["jumlah_benar"].as_i64().unwrap_or(0);
        let total = r["total_soal"].as_i64().unwrap_or(0);
        let poin_d = r["poin_diperoleh"].as_f64().unwrap_or(0.0);
        let poin_t = r["total_poin"].as_f64().unwrap_or(0.0);
        let nilai = r["nilai"].as_f64().unwrap_or(0.0);
        let menunggu = r["menunggu_penilaian"].as_i64().unwrap_or(0);
        let durasi = r["durasi_pengerjaan"].as_i64().unwrap_or(0);
        let jml_pelanggaran = r["jumlah_pelanggaran"].as_i64().unwrap_or(0);
        let status = r["status_akhir"].as_str().unwrap_or("hijau");
        let status_cls = match status {
            "kuning" => "badge-kuning",
            "merah" => "badge-merah",
            _ => "badge-hijau",
        };
        let catatan = r["catatan_pengawas"].as_str().unwrap_or("").to_string();
        let menunggu_badge = if menunggu > 0 { r#"<span class="badge text-bg-warning ms-1">menunggu</span>"# } else { "" };
        rows += &format!(r#"<tr>
  <td>{n}</td><td>{nim}</td><td>{nama}</td>
  <td>{benar}/{total}</td>
  <td>{poin_d:.2}/{poin_t:.2}</td>
  <td class="fw-bold">{nilai:.2}{menunggu_badge}</td>
  <td>{durasi}</td>
  <td>{jml_p}</td>
  <td><span class="badge {status_cls}">{status_up}</span></td>
  <td class="small text-muted">{catatan}</td>
</tr>"#,
            n = i + 1,
            nim = db::e(nim), nama = db::e(nama),
            benar = benar, total = total,
            poin_d = poin_d, poin_t = poin_t,
            nilai = nilai,
            menunggu_badge = menunggu_badge,
            durasi = db::format_durasi(durasi),
            jml_p = jml_pelanggaran,
            status_cls = status_cls,
            status_up = {let s = status.to_string(); let mut c = s.chars(); c.next().map(|x| x.to_uppercase().to_string() + c.as_str()).unwrap_or_default()},
            catatan = if catatan.is_empty() { "—".to_string() } else { db::e(&catatan) },
        );
    }
    if rows.is_empty() {
        rows = r#"<tr><td colspan="10" class="text-center text-muted py-3">Belum ada peserta yang selesai.</td></tr>"#.to_string();
    }

    let body = format!(r##"
<div class="d-flex justify-content-between align-items-center mb-3">
  <div>
    <h4 class="mb-0">{judul}</h4>
    <span class="text-muted small">{mapel} · Kode: <strong>{kode}</strong></span>
  </div>
  <div class="d-flex flex-wrap gap-2 justify-content-end">
    <a href="/pengawas/rekap_nilai" class="btn btn-sm btn-outline-secondary"><i class="bi bi-arrow-left"></i> Semua Sesi</a>
    <a href="/pengawas/rekap_pdf?id_sesi={sesi_id}" class="btn btn-sm btn-outline-danger">
      <i class="bi bi-file-earmark-pdf"></i> Unduh PDF</a>
    <a href="/pengawas/analisis_butir?id_sesi={sesi_id}" class="btn btn-sm btn-info text-white">
      <i class="bi bi-graph-up"></i> Analisis per Peserta</a>
    <a href="/pengawas/nilai_isian?id_sesi={sesi_id}" class="btn btn-sm btn-outline-primary">
      <i class="bi bi-pencil-square"></i> Koreksi Isian</a>
    <button class="btn btn-sm btn-outline-danger" data-bs-toggle="modal" data-bs-target="#modal-hapus-sesi">
      <i class="bi bi-trash"></i> Hapus Sesi
    </button>
  </div>
</div>
<div class="row g-3 mb-3">
  <div class="col-12 col-sm-4"><div class="card border-0 shadow-sm h-100"><div class="card-body py-3">
    <div class="text-muted small">Peserta selesai</div><div class="fs-4 fw-bold">{total_peserta}</div>
  </div></div></div>
  <div class="col-12 col-sm-4"><div class="card border-0 shadow-sm h-100"><div class="card-body py-3">
    <div class="text-muted small">Rata-rata nilai</div><div class="fs-4 fw-bold">{nilai_rata:.2}</div>
  </div></div></div>
  <div class="col-12 col-sm-4"><div class="card border-0 shadow-sm h-100"><div class="card-body py-3">
    <div class="text-muted small">Menunggu koreksi</div><div class="fs-4 fw-bold">{menunggu}</div>
  </div></div></div>
</div>
<div class="card border-0 shadow-sm">
  <div class="table-responsive">
    <table class="table table-hover table-striped align-middle mb-0">
      <thead class="table-light"><tr>
        <th>#</th><th>NIM</th><th>Nama</th><th>Benar/Total</th><th>Poin</th><th>Nilai</th>
        <th>Durasi</th><th>Pelanggaran</th><th>Status</th><th>Catatan Pengawas</th>
      </tr></thead>
      <tbody>{rows}</tbody>
    </table>
  </div>
</div>
<!-- Modal hapus -->
<div class="modal fade" id="modal-hapus-sesi" tabindex="-1">
  <div class="modal-dialog"><div class="modal-content">
    <div class="modal-header border-0">
      <h5 class="modal-title text-danger"><i class="bi bi-exclamation-triangle-fill"></i> Hapus Seluruh Data Sesi</h5>
      <button type="button" class="btn-close" data-bs-dismiss="modal"></button>
    </div>
    <div class="modal-body">
      <p>Tindakan ini menghapus semua data sesi ini secara permanen.</p>
      <p class="text-danger fw-bold mb-0">Data yang sudah dihapus tidak dapat dipulihkan.</p>
    </div>
    <div class="modal-footer">
      <button class="btn btn-secondary" data-bs-dismiss="modal">Batal</button>
      <form method="post" action="/pengawas/rekap_nilai?id_sesi={sesi_id}">
        <input type="hidden" name="hapus_sesi" value="1">
        <button type="submit" class="btn btn-danger"><i class="bi bi-trash"></i> Ya, Hapus</button>
      </form>
    </div>
  </div></div>
</div>"##,
        judul = db::e(&sesi.judul_ujian),
        mapel = db::e(&sesi.mata_kuliah),
        kode = db::e(&sesi.kode_ujian),
        rows = rows,
        sesi_id = sesi.id_sesi,
        total_peserta = total_peserta,
        nilai_rata = nilai_rata,
        menunggu = menunggu,
    );

    Html(format!("{}{}{}", layout_open("Rekap Nilai", "rekap", &sess.username), body, layout_close()))
}

fn build_rekap_pdf(
    sesi: &crate::models::sesi::SesiWithPaket,
    rekap: &[serde_json::Value],
) -> Vec<u8> {
    let mut records = Vec::new();
    for (i, row) in rekap.iter().enumerate() {
        let nim = pdf_field(row["nim"].as_str().unwrap_or(""), 12);
        let nama = pdf_field(row["nama"].as_str().unwrap_or(""), 20);
        let nilai = row["nilai"].as_f64().unwrap_or(0.0);
        let benar = row["jumlah_benar"].as_i64().unwrap_or(0);
        let total = row["total_soal"].as_i64().unwrap_or(0);
        let poin = row["poin_diperoleh"].as_f64().unwrap_or(0.0);
        let total_poin = row["total_poin"].as_f64().unwrap_or(0.0);
        let durasi = db::format_durasi(row["durasi_pengerjaan"].as_i64().unwrap_or(0));
        let status = pdf_field(row["status_akhir"].as_str().unwrap_or("hijau"), 8);
        records.push(format!(
            "{:>3} {:<12} {:<20} {:>6.2} {:>3}/{:<3} {:>7.2}/{:<7.2} {:<11} {:<8}",
            i + 1, nim, nama, nilai, benar, total, poin, total_poin, durasi, status
        ));
    }
    if records.is_empty() {
        records.push("Belum ada hasil peserta.".to_string());
    }

    let mut pages = Vec::new();
    for (page_index, page_rows) in records.chunks(42).enumerate() {
        let mut content = Vec::new();
        let mut y = 800;
        pdf_draw_text(&mut content, 42, y, 14, "Rekap Nilai");
        y -= 22;
        pdf_draw_text(&mut content, 42, y, 9, &format!(
            "{} | {} | Kode: {}",
            pdf_field(&sesi.judul_ujian, 38),
            pdf_field(&sesi.mata_kuliah, 28),
            pdf_field(&sesi.kode_ujian, 12),
        ));
        y -= 22;
        pdf_draw_text(&mut content, 42, y, 7, "No  NIM          Nama                 Nilai  Benar/Total   Poin           Durasi      Status");
        y -= 12;
        pdf_draw_text(&mut content, 42, y, 7, "----------------------------------------------------------------------------------------");
        y -= 14;
        for line in page_rows {
            pdf_draw_text(&mut content, 42, y, 7, line);
            y -= 13;
        }
        pdf_draw_text(&mut content, 480, 28, 8, &format!("Halaman {}", page_index + 1));
        pages.push(content);
    }
    assemble_pdf(pages)
}

fn pdf_field(value: &str, max_chars: usize) -> String {
    value.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .map(|c| if c.is_control() || pdf_winansi(c).is_none() { '?' } else { c })
        .take(max_chars)
        .collect()
}

fn pdf_winansi(c: char) -> Option<u8> {
    match c as u32 {
        0x20..=0x7e | 0xa0..=0xff => Some(c as u8),
        0x20ac => Some(0x80),
        0x201a => Some(0x82),
        0x0192 => Some(0x83),
        0x201e => Some(0x84),
        0x2026 => Some(0x85),
        0x2020 => Some(0x86),
        0x2021 => Some(0x87),
        0x02c6 => Some(0x88),
        0x2030 => Some(0x89),
        0x0160 => Some(0x8a),
        0x2039 => Some(0x8b),
        0x0152 => Some(0x8c),
        0x017d => Some(0x8e),
        0x2018 => Some(0x91),
        0x2019 => Some(0x92),
        0x201c => Some(0x93),
        0x201d => Some(0x94),
        0x2022 => Some(0x95),
        0x2013 => Some(0x96),
        0x2014 => Some(0x97),
        0x02dc => Some(0x98),
        0x2122 => Some(0x99),
        0x0161 => Some(0x9a),
        0x203a => Some(0x9b),
        0x0153 => Some(0x9c),
        0x017e => Some(0x9e),
        0x0178 => Some(0x9f),
        _ => None,
    }
}

fn pdf_draw_text(content: &mut Vec<u8>, x: i32, y: i32, size: u8, text: &str) {
    content.extend_from_slice(format!("BT /F1 {} Tf {} {} Td (", size, x, y).as_bytes());
    for c in text.chars() {
        let byte = pdf_winansi(c).unwrap_or(b'?');
        if matches!(byte, b'(' | b')' | b'\\') {
            content.push(b'\\');
        }
        content.push(byte);
    }
    content.extend_from_slice(b") Tj ET\n");
}

fn assemble_pdf(pages: Vec<Vec<u8>>) -> Vec<u8> {
    let page_ids: Vec<usize> = (0..pages.len()).map(|i| 3 + i * 2).collect();
    let font_id = 3 + pages.len() * 2;
    let kids = page_ids.iter().map(|id| format!("{} 0 R", id)).collect::<Vec<_>>().join(" ");
    let mut objects = vec![Vec::new()];
    objects.push(b"<< /Type /Catalog /Pages 2 0 R >>".to_vec());
    objects.push(format!("<< /Type /Pages /Kids [{}] /Count {} >>", kids, pages.len()).into_bytes());

    for (i, content) in pages.into_iter().enumerate() {
        let page_id = 3 + i * 2;
        let content_id = page_id + 1;
        objects.push(format!(
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 595 842] /Resources << /Font << /F1 {} 0 R >> >> /Contents {} 0 R >>",
            font_id, content_id
        ).into_bytes());
        let mut stream = format!("<< /Length {} >>\nstream\n", content.len()).into_bytes();
        stream.extend_from_slice(&content);
        stream.extend_from_slice(b"endstream");
        objects.push(stream);
    }
    objects.push(b"<< /Type /Font /Subtype /Type1 /BaseFont /Courier /Encoding /WinAnsiEncoding >>".to_vec());

    let mut pdf = b"%PDF-1.4\n".to_vec();
    let mut offsets = vec![0usize];
    for (id, object) in objects.iter().enumerate().skip(1) {
        offsets.push(pdf.len());
        pdf.extend_from_slice(format!("{} 0 obj\n", id).as_bytes());
        pdf.extend_from_slice(object);
        pdf.extend_from_slice(b"\nendobj\n");
    }
    let xref_offset = pdf.len();
    pdf.extend_from_slice(format!("xref\n0 {}\n0000000000 65535 f \n", offsets.len()).as_bytes());
    for offset in offsets.iter().skip(1) {
        pdf.extend_from_slice(format!("{:010} 00000 n \n", offset).as_bytes());
    }
    pdf.extend_from_slice(format!(
        "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{}\n%%EOF\n",
        offsets.len(), xref_offset
    ).as_bytes());
    pdf
}

// ── Profil ────────────────────────────────────────────────────────────────────

async fn profil_get(
    State(state): State<AppState>,
    AuthPengawas(sess): AuthPengawas,
) -> impl IntoResponse {
    let p = db::pengawas::find_by_id(&state.db, sess.id_pengawas).await.unwrap_or(None);
    let (nama, kode) = p.as_ref().map(|x| (x.nama.as_str(), x.kode_reset.as_deref().unwrap_or("(belum dibuat)"))).unwrap_or(("", "(belum dibuat)"));
    Html(format!("{}{}{}", layout_open("Profil","profil",&sess.username),
        profil_body(&sess.username, nama, kode, "", ""), layout_close()))
}

#[derive(Deserialize)]
struct ProfilForm {
    aksi: String,
    pw_lama: Option<String>,
    pw_baru: Option<String>,
    pw_konfirm: Option<String>,
}

async fn profil_post(
    State(state): State<AppState>,
    AuthPengawas(sess): AuthPengawas,
    _jar: PrivateCookieJar<Key>,
    Form(form): Form<ProfilForm>,
) -> impl IntoResponse {
    let p = db::pengawas::find_by_id(&state.db, sess.id_pengawas).await.unwrap_or(None);
    let (nama, kode_str) = p.as_ref().map(|x| (x.nama.clone(), x.kode_reset.clone().unwrap_or_else(|| "(belum dibuat)".to_string()))).unwrap_or_default();

    match form.aksi.as_str() {
        "ganti_password" => {
            let pw_lama = form.pw_lama.unwrap_or_default();
            let pw_baru = form.pw_baru.unwrap_or_default();
            let pw_konfirm = form.pw_konfirm.unwrap_or_default();
            if let Some(ref pdata) = p {
                if !bcrypt::verify(&pw_lama, &pdata.password).unwrap_or(false) {
                    return Html(format!("{}{}{}", layout_open("Profil","profil",&sess.username),
                        profil_body(&sess.username, &nama, &kode_str, "Password lama tidak cocok.", ""), layout_close())).into_response();
                }
                if pw_baru.len() < 8 {
                    return Html(format!("{}{}{}", layout_open("Profil","profil",&sess.username),
                        profil_body(&sess.username, &nama, &kode_str, "Password baru minimal 8 karakter.", ""), layout_close())).into_response();
                }
                if pw_baru != pw_konfirm {
                    return Html(format!("{}{}{}", layout_open("Profil","profil",&sess.username),
                        profil_body(&sess.username, &nama, &kode_str, "Konfirmasi password tidak sama.", ""), layout_close())).into_response();
                }
                if let Ok(hash) = bcrypt::hash(&pw_baru, 12) {
                    let _ = db::pengawas::update_password(&state.db, sess.id_pengawas, hash).await;
                    return Html(format!("{}{}{}", layout_open("Profil","profil",&sess.username),
                        profil_body(&sess.username, &nama, &kode_str, "", "Password berhasil diperbarui."), layout_close())).into_response();
                }
            }
            Html(format!("{}{}{}", layout_open("Profil","profil",&sess.username),
                profil_body(&sess.username, &nama, &kode_str, "Gagal memperbarui password.", ""), layout_close())).into_response()
        }
        "generate_reset" => {
            use rand::Rng;
            let kode: String = {
                let mut rng = rand::thread_rng();
                (0..12).map(|_| rng.sample(rand::distributions::Alphanumeric) as char).map(|c| c.to_ascii_uppercase()).collect()
            };
            let _ = db::pengawas::update_kode_reset(&state.db, sess.id_pengawas, Some(kode.clone())).await;
            Html(format!("{}{}{}", layout_open("Profil","profil",&sess.username),
                profil_body(&sess.username, &nama, &kode, "", "Kode reset berhasil diperbarui."), layout_close())).into_response()
        }
        _ => Html(format!("{}{}{}", layout_open("Profil","profil",&sess.username),
            profil_body(&sess.username, &nama, &kode_str, "", ""), layout_close())).into_response()
    }
}

fn profil_body(username: &str, nama: &str, kode_reset: &str, error: &str, success: &str) -> String {
    let err_html = if !error.is_empty() { format!(r#"<div class="alert alert-danger alert-dismissible">{}<button type="button" class="btn-close" data-bs-dismiss="alert"></button></div>"#, db::e(error)) } else { String::new() };
    let ok_html = if !success.is_empty() { format!(r#"<div class="alert alert-success alert-dismissible">{}<button type="button" class="btn-close" data-bs-dismiss="alert"></button></div>"#, db::e(success)) } else { String::new() };
    format!(r#"<h4 class="mb-4">Profil Pengawas</h4>
{err_html}{ok_html}
<div class="row g-4" style="max-width:860px">
  <div class="col-12"><div class="card border-0 shadow-sm"><div class="card-body p-4">
    <h6 class="fw-bold mb-3"><i class="bi bi-person-circle me-1"></i> Informasi Akun</h6>
    <dl class="row mb-0">
      <dt class="col-sm-3 text-muted">Nama</dt><dd class="col-sm-9">{nama}</dd>
      <dt class="col-sm-3 text-muted">Username</dt><dd class="col-sm-9">{username}</dd>
    </dl>
  </div></div></div>
  <div class="col-md-6"><div class="card border-0 shadow-sm h-100"><div class="card-body p-4">
    <h6 class="fw-bold mb-3"><i class="bi bi-key me-1"></i> Ganti Password</h6>
    <form method="post">
      <input type="hidden" name="aksi" value="ganti_password">
      <div class="mb-3"><label class="form-label small">Password Lama</label>
        <input type="password" name="pw_lama" class="form-control" required></div>
      <div class="mb-3"><label class="form-label small">Password Baru (min 8)</label>
        <input type="password" name="pw_baru" class="form-control" required minlength="8"></div>
      <div class="mb-4"><label class="form-label small">Konfirmasi</label>
        <input type="password" name="pw_konfirm" class="form-control" required minlength="8"></div>
      <button class="btn btn-primary">Simpan Password</button>
    </form>
  </div></div></div>
  <div class="col-md-6"><div class="card border-0 shadow-sm h-100"><div class="card-body p-4">
    <h6 class="fw-bold mb-3"><i class="bi bi-shield-lock me-1"></i> Kode Reset Password</h6>
    <div class="mb-3"><label class="form-label small">Kode Reset Saat Ini</label>
      <input type="text" class="form-control font-monospace" value="{kode_reset}" readonly></div>
    <form method="post">
      <input type="hidden" name="aksi" value="generate_reset">
      <button class="btn btn-outline-warning"><i class="bi bi-arrow-clockwise me-1"></i> Generate Ulang</button>
    </form>
    <div class="form-text mt-2 text-warning">Simpan kode ini di tempat aman.</div>
  </div></div></div>
  <div class="col-12"><div class="card border-0 shadow-sm"><div class="card-body p-4">
    <h6 class="fw-bold mb-3"><i class="bi bi-file-earmark-word me-1"></i> Template Soal DOCX</h6>
    <p class="text-muted small mb-3">Unduh template soal dalam format DOCX. Isi soal sesuai format,
    lalu upload di menu <strong>Bank Soal → Upload DOCX</strong>.</p>
    <div class="d-flex flex-wrap gap-2">
      <a href="/pengawas/template-soal?jenis=pg" class="btn btn-outline-primary">
        <i class="bi bi-download me-1"></i> Template Pilihan Ganda</a>
      <a href="/pengawas/template-soal?jenis=pg_lengkap" class="btn btn-outline-secondary">
        <i class="bi bi-download me-1"></i> Template Lengkap (semua jenis)</a>
    </div>
    <div class="alert alert-light border mt-3 small">
      <strong>Format yang didukung:</strong><br>
      Nomor soal: <code>1.</code> atau <code>1)</code><br>
      Jenis: <code>[PG]</code>, <code>[PGK]</code>, <code>[BS]</code>, <code>[ISIAN]</code>, atau <code>[URAIAN]</code><br>
      Opsi PG/PGK: label berurutan <code>A.</code>, <code>B.</code>, …, <code>AA.</code><br>
      Kunci: <code>Kunci: B</code>; PGK menerima beberapa label, Benar/Salah menerima <code>Benar</code>/<code>Salah</code>,
      Isian menerima jawaban, dan Uraian menerima rubrik.
    </div>
  </div></div></div>
</div>"#,
        err_html = err_html, ok_html = ok_html,
        nama = db::e(nama), username = db::e(username), kode_reset = db::e(kode_reset),
    )
}

// ── Download Template Soal DOCX ───────────────────────────────────────────────

#[derive(Deserialize)]
struct TemplateQuery { jenis: Option<String> }

async fn template_soal_download(
    _auth: AuthPengawas,
    Query(q): Query<TemplateQuery>,
) -> impl IntoResponse {
    let jenis = q.jenis.as_deref().unwrap_or("pg");
    let (filename, content) = match jenis {
        "pg_lengkap" => (
            "template_soal_lengkap.docx",
            build_docx(TEMPLATE_LENGKAP),
        ),
        _ => (
            "template_soal_pg.docx",
            build_docx(TEMPLATE_PG),
        ),
    };

    (
        [
            ("Content-Type", "application/vnd.openxmlformats-officedocument.wordprocessingml.document"),
            ("Content-Disposition", &format!("attachment; filename=\"{}\"", filename) as &str),
            ("Cache-Control", "no-cache"),
        ],
        content,
    ).into_response()
}

/// Contoh sederhana untuk soal PG
const TEMPLATE_PG: &str = r#"1. Contoh soal pertama – hapus dan ganti dengan soal Anda
A. Opsi pertama
B. Opsi kedua
C. Opsi ketiga
D. Opsi keempat
E. Opsi kelima
F. Opsi keenam (opsi dapat ditambah lagi)
Kunci: A

2. Contoh soal kedua
A. Jawaban salah
B. Jawaban benar
C. Jawaban salah
D. Jawaban salah
Kunci: B

3. Rumus luas lingkaran adalah
A. pi x r
B. 2 x pi x r
C. pi x r x r
D. 2 x pi x r x r
Kunci: C"#;

/// Template lengkap dengan contoh semua jenis soal yang didukung
const TEMPLATE_LENGKAP: &str = r#"=== TEMPLATE SOAL CBT ===
Panduan:
- Awali soal dengan nomor, lalu jenis dalam tanda kurung siku: [PG], [PGK], [BS], [ISIAN], atau [URAIAN].
- Jenis tanpa penanda dianggap PG agar dokumen lama tetap dapat diimpor.
- Opsi PG/PGK diawali label berurutan: A. ..., B. ..., dan seterusnya.
- PG memakai satu label kunci; PGK memakai beberapa label dipisahkan koma.
- BS memakai Kunci: Benar atau Kunci: Salah (B/S juga diterima).
- Isian memakai Kunci: diikuti jawaban; Uraian memakai Rubrik: diikuti pedoman penilaian.
- Opsi dapat berjumlah lebih dari lima (setelah Z, gunakan AA, AB, dan seterusnya).
=======================================

1. [PG] Ibu kota Indonesia adalah
A. Bandung
B. Jakarta
C. Surabaya
D. Medan
E. Yogyakarta
F. Makassar
Kunci: B

2. [BS] Air membeku pada suhu 0 derajat Celsius
Kunci: Benar

3. [PGK] Pilih semua bilangan prima
A. 2
B. 4
C. 5
D. 9
E. 11
F. 12
Kunci: A, C, E

4. [ISIAN] Sebutkan planet tempat manusia tinggal
Kunci: Bumi

5. [URAIAN] Jelaskan satu cara menjaga kebersihan lingkungan
Rubrik: Jawaban menyebut tindakan yang relevan dan menjelaskan manfaatnya."#;

/// Bungkus konten teks menjadi file DOCX (ZIP+XML) di-memory
fn build_docx(konten: &str) -> Vec<u8> {
    use std::io::Write;

    // Bungkus tiap baris menjadi paragraf <w:p>
    let paragraphs: String = konten.lines().map(|line| {
        let escaped = line
            .replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
            .replace('"', "&quot;");
        format!(
            "<w:p><w:r><w:rPr><w:lang w:val=\"id-ID\"/></w:rPr><w:t xml:space=\"preserve\">{}</w:t></w:r></w:p>",
            escaped
        )
    }).collect();

    let document_xml = format!(r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<w:document xmlns:wpc="http://schemas.microsoft.com/office/word/2010/wordprocessingCanvas"
            xmlns:mc="http://schemas.openxmlformats.org/markup-compatibility/2006"
            xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"
            xmlns:w14="http://schemas.microsoft.com/office/word/2010/wordml"
            mc:Ignorable="w14">
<w:body>
{paragraphs}
<w:sectPr>
  <w:pgSz w:w="12240" w:h="15840"/>
  <w:pgMar w:top="1440" w:right="1440" w:bottom="1440" w:left="1440"/>
</w:sectPr>
</w:body>
</w:document>"#, paragraphs = paragraphs);

    let content_types = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
  <Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>
  <Default Extension="xml" ContentType="application/xml"/>
  <Override PartName="/word/document.xml"
    ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/>
  <Override PartName="/word/styles.xml"
    ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.styles+xml"/>
</Types>"#;

    let rels_root = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1"
    Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument"
    Target="word/document.xml"/>
</Relationships>"#;

    let rels_word = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1"
    Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles"
    Target="styles.xml"/>
</Relationships>"#;

    let styles_xml = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<w:styles xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main">
  <w:docDefaults>
    <w:rPrDefault><w:rPr>
      <w:rFonts w:ascii="Calibri" w:hAnsi="Calibri"/>
      <w:sz w:val="24"/>
      <w:lang w:val="id-ID" w:eastAsia="id-ID" w:bidi="ar-SA"/>
    </w:rPr></w:rPrDefault>
  </w:docDefaults>
</w:styles>"#;

    // Buat ZIP di memory
    let buf = Vec::new();
    let cursor = std::io::Cursor::new(buf);
    let mut zip = zip::ZipWriter::new(cursor);
    let opts = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);

    let write_entry = |z: &mut zip::ZipWriter<std::io::Cursor<Vec<u8>>>, name: &str, data: &str| {
        z.start_file(name, opts).ok();
        z.write_all(data.as_bytes()).ok();
    };

    write_entry(&mut zip, "[Content_Types].xml", content_types);
    write_entry(&mut zip, "_rels/.rels", rels_root);
    write_entry(&mut zip, "word/document.xml", &document_xml);
    write_entry(&mut zip, "word/_rels/document.xml.rels", rels_word);
    write_entry(&mut zip, "word/styles.xml", styles_xml);

    zip.finish().map(|c| c.into_inner()).unwrap_or_default()
}

#[derive(Deserialize)]
struct AnalisisQuery { id_sesi: i64 }

async fn analisis_butir(
    State(state): State<AppState>,
    AuthPengawas(sess): AuthPengawas,
    Query(q): Query<AnalisisQuery>,
) -> impl IntoResponse {
    let sesi = match db::sesi::find_with_paket_owned(&state.db, q.id_sesi, sess.id_pengawas).await {
        Ok(Some(sesi)) => sesi,
        Ok(None) => return Redirect::to("/pengawas/rekap_nilai").into_response(),
        Err(e) => {
            tracing::error!("gagal memuat sesi {} untuk analisis: {}", q.id_sesi, e);
            return (axum::http::StatusCode::INTERNAL_SERVER_ERROR, "Gagal memuat analisis.").into_response();
        }
    };

    struct AnalisisRow {
        id_peserta: i64,
        nim: String,
        nama: String,
        id_soal: i64,
        teks: String,
        jenis: String,
        poin: f64,
        jawaban: Option<String>,
        skor: Option<i64>,
    }

    let id_paket = sesi.id_paket;
    let id_sesi = q.id_sesi;
    let rows: Vec<AnalisisRow> = match state.db.call(move |conn| {
        let mut st = conn.prepare("
            SELECT pu.id_peserta,pu.nim,pu.nama,s.id_soal,s.teks_soal,s.jenis,s.poin,
                   j.jawaban,j.skor_persen
            FROM hasil_ujian h
            JOIN peserta_ujian pu ON pu.id_peserta=h.id_peserta
            JOIN soal s ON s.id_paket=?1
            LEFT JOIN jawaban_peserta j ON j.id_peserta=pu.id_peserta AND j.id_soal=s.id_soal
            WHERE h.id_sesi=?2
            ORDER BY pu.nama,pu.nim,s.urutan,s.id_soal
        ")?;
        let rows = st.query_map(rusqlite::params![id_paket, id_sesi], |r| {
            Ok(AnalisisRow {
                id_peserta: r.get(0)?,
                nim: r.get(1)?,
                nama: r.get(2)?,
                id_soal: r.get(3)?,
                teks: r.get(4)?,
                jenis: r.get(5)?,
                poin: r.get(6)?,
                jawaban: r.get(7)?,
                skor: r.get(8)?,
            })
        })?;
        let mut result = Vec::new();
        for row in rows { result.push(row?); }
        Ok(result)
    }).await {
        Ok(rows) => rows,
        Err(e) => {
            tracing::error!("gagal menghitung analisis sesi {}: {}", q.id_sesi, e);
            return (axum::http::StatusCode::INTERNAL_SERVER_ERROR, "Gagal memuat analisis butir.").into_response();
        }
    };

    let peserta_count = rows.iter().map(|row| row.id_peserta).collect::<std::collections::HashSet<_>>().len();
    let menunggu = rows.iter().filter(|row| {
        row.jawaban.as_ref().map(|answer| !answer.trim().is_empty()).unwrap_or(false)
            && row.skor.is_none()
            && matches!(row.jenis.as_str(), "isian" | "uraian")
    }).count();
    let mut nomor_soal = HashMap::new();
    let mut nomor_berikutnya = 1;
    let mut table_rows = String::new();
    for row in &rows {
        let nomor = *nomor_soal.entry(row.id_soal).or_insert_with(|| {
            let current = nomor_berikutnya;
            nomor_berikutnya += 1;
            current
        });
        let answer = row.jawaban.as_deref().unwrap_or("").trim();
        let jawaban = if answer.is_empty() { "Belum dijawab" } else { answer };
        let skor = row.skor.map(|value| format!("{value}/100")).unwrap_or_else(|| {
            if matches!(row.jenis.as_str(), "isian" | "uraian") && !answer.is_empty() {
                "Menunggu koreksi".to_string()
            } else {
                "—".to_string()
            }
        });
        let nilai_poin = row.skor.map(|value| format!("{:.2}", row.poin * value as f64 / 100.0))
            .unwrap_or_else(|| "—".to_string());
        table_rows += &format!(r#"<tr>
  <td class="text-nowrap">{nomor}</td>
  <td class="text-nowrap">{nim}</td>
  <td>{nama}</td>
  <td><div class="fw-semibold">{teks}</div><span class="badge bg-info text-dark">{jenis}</span></td>
  <td class="text-break" style="min-width:180px;max-width:360px">{jawaban}</td>
  <td class="text-nowrap">{skor}</td>
  <td class="text-nowrap">{nilai_poin}</td>
</tr>"#,
            nomor = nomor,
            nim = db::e(&row.nim),
            nama = db::e(&row.nama),
            teks = db::e(&row.teks),
            jenis = db::e(&row.jenis),
            jawaban = db::e(jawaban),
            skor = skor,
            nilai_poin = nilai_poin,
        );
    }
    if table_rows.is_empty() {
        table_rows = r#"<tr><td colspan="7" class="text-center text-muted py-3">Belum ada peserta yang menyelesaikan ujian.</td></tr>"#.to_string();
    }

    let body = format!(r#"<div class="d-flex flex-wrap justify-content-between align-items-center gap-2 mb-3">
  <div>
    <h4 class="mb-0">Analisis Butir per Peserta</h4>
    <span class="text-muted small">{judul} · {kode}</span>
  </div>
  <div class="d-flex flex-wrap gap-2">
    <a href="/pengawas/nilai_isian?id_sesi={id}" class="btn btn-sm btn-outline-primary">
      <i class="bi bi-pencil-square"></i> Koreksi Isian/Uraian</a>
    <a href="/pengawas/rekap_nilai?id_sesi={id}" class="btn btn-sm btn-outline-secondary">
      <i class="bi bi-arrow-left"></i> Rekap</a>
  </div>
</div>
<div class="row g-3 mb-3">
  <div class="col-6 col-md-4"><div class="card border-0 shadow-sm"><div class="card-body py-3">
    <div class="text-muted small">Peserta selesai</div><div class="fs-4 fw-bold">{peserta_count}</div>
  </div></div></div>
  <div class="col-6 col-md-4"><div class="card border-0 shadow-sm"><div class="card-body py-3">
    <div class="text-muted small">Jawaban menunggu koreksi</div><div class="fs-4 fw-bold">{menunggu}</div>
  </div></div></div>
  <div class="col-12 col-md-4"><div class="card border-0 shadow-sm"><div class="card-body py-3">
    <div class="text-muted small">Rincian jawaban</div><div class="fs-4 fw-bold">{row_count}</div>
  </div></div></div>
</div>
<div class="card border-0 shadow-sm">
  <div class="table-responsive">
    <table class="table table-hover table-striped align-middle mb-0 small">
      <thead class="table-light"><tr>
        <th>No. Soal</th><th>NIM</th><th>Nama Peserta</th><th>Soal</th>
        <th>Jawaban Peserta</th><th>Skor</th><th>Poin</th>
      </tr></thead>
      <tbody>{rows}</tbody>
    </table>
  </div>
</div>"#,
        judul = db::e(&sesi.judul_ujian),
        kode = db::e(&sesi.kode_ujian),
        id = q.id_sesi,
        peserta_count = peserta_count,
        menunggu = menunggu,
        row_count = rows.len(),
        rows = table_rows,
    );

    Html(format!("{}{}{}", layout_open("Analisis Butir","rekap",&sess.username), body, layout_close())).into_response()
}

// ── Nilai Isian Manual ────────────────────────────────────────────────────────

#[derive(Deserialize)]
struct NilaiIsianQuery { id_sesi: i64 }

async fn nilai_isian_get(
    State(state): State<AppState>,
    AuthPengawas(sess): AuthPengawas,
    Query(q): Query<NilaiIsianQuery>,
) -> impl IntoResponse {
    render_nilai_isian(&state, &sess, q.id_sesi, "").await.into_response()
}

#[derive(Deserialize)]
struct NilaiIsianForm {
    id_jawaban: i64,
    skor: i64,
}

async fn nilai_isian_post(
    State(state): State<AppState>,
    AuthPengawas(sess): AuthPengawas,
    Query(q): Query<NilaiIsianQuery>,
    Form(form): Form<NilaiIsianForm>,
) -> impl IntoResponse {
    let skor = form.skor.clamp(0, 100);
    // Verifikasi kepemilikan via id_sesi
    let ok: bool = state.db.call({
        let id_jw = form.id_jawaban;
        let id_sesi = q.id_sesi;
        let id_pg = sess.id_pengawas;
        move |conn| {
            let n: i64 = conn.query_row(
                "SELECT COUNT(*) FROM jawaban_peserta j
                 JOIN peserta_ujian pu ON pu.id_peserta=j.id_peserta
                 JOIN sesi_ujian s ON s.id_sesi=pu.id_sesi
                 WHERE j.id_jawaban=?1 AND pu.id_sesi=?2 AND s.id_pengawas=?3",
                rusqlite::params![id_jw, id_sesi, id_pg], |r| r.get(0),
            )?;
            Ok(n > 0)
        }
    }).await.unwrap_or(false);

    if ok {
        let id_jw = form.id_jawaban;
        if let Err(e) = state.db.call(move |conn| {
            conn.execute(
                "UPDATE jawaban_peserta SET skor_persen=?1, catatan='koreksi manual pengawas' WHERE id_jawaban=?2",
                rusqlite::params![skor, id_jw],
            )?;
            Ok(())
        }).await {
            tracing::error!("gagal menyimpan koreksi jawaban {}: {}", id_jw, e);
            return render_nilai_isian(&state, &sess, q.id_sesi, "Gagal menyimpan skor jawaban.").await.into_response();
        }
        // Hitung ulang hasil peserta yang bersangkutan
        let id_peserta: Option<i64> = match state.db.call(move |conn| {
            let id = conn.query_row("SELECT id_peserta FROM jawaban_peserta WHERE id_jawaban=?1",
                rusqlite::params![id_jw], |r| r.get(0))?;
            Ok(Some(id))
        }).await {
            Ok(id) => id,
            Err(e) => {
                tracing::error!("gagal mencari peserta untuk jawaban {}: {}", id_jw, e);
                return render_nilai_isian(&state, &sess, q.id_sesi, "Gagal memuat ulang hasil peserta.").await.into_response();
            }
        };
        if let Some(id_p) = id_peserta {
            if let Err(e) = crate::logic::hitung_ulang_hasil(&state.db, id_p).await {
                tracing::error!("gagal menghitung ulang hasil peserta {}: {}", id_p, e);
                return render_nilai_isian(&state, &sess, q.id_sesi, "Skor tersimpan, tetapi nilai rekap gagal diperbarui.").await.into_response();
            }
        }
    } else {
        return render_nilai_isian(&state, &sess, q.id_sesi, "Jawaban tidak ditemukan pada sesi ini.").await.into_response();
    }

    Redirect::to(&format!("/pengawas/nilai_isian?id_sesi={}", q.id_sesi)).into_response()
}

async fn render_nilai_isian(
    state: &AppState,
    sess: &crate::middleware::session::SessionPengawas,
    id_sesi: i64,
    msg: &str,
) -> Html<String> {
    let sesi = db::sesi::find_with_paket_owned(&state.db, id_sesi, sess.id_pengawas).await.unwrap_or(None);
    if sesi.is_none() {
        return Html(format!("{}<div class='alert alert-danger'>Sesi tidak ditemukan.</div>{}",
            layout_open("Nilai Isian","rekap",&sess.username), layout_close()));
    }
    let sesi = sesi.unwrap();

    struct JwRow {
        id: i64,
        nim: String,
        nama: String,
        jenis: String,
        teks_soal: String,
        kunci: String,
        jawaban: String,
        skor: Option<i64>,
        catatan: Option<String>,
        ai_skor: Option<i64>,
        ai_feedback: Option<String>,
        ai_status: Option<String>,
        ai_error: Option<String>,
        poin: f64,
    }
    let daftar: Vec<JwRow> = state.db.call(move |conn| {
        let mut st = conn.prepare("
            SELECT j.id_jawaban, pu.nim, pu.nama, s.jenis, s.teks_soal, s.kunci_teks,
                   j.jawaban, j.skor_persen, j.catatan, j.ai_skor, j.ai_feedback,
                   j.ai_status, j.ai_error, s.poin
            FROM jawaban_peserta j
            JOIN peserta_ujian pu ON pu.id_peserta=j.id_peserta
            JOIN soal s ON s.id_soal=j.id_soal
            WHERE pu.id_sesi=?1 AND s.jenis IN ('isian','uraian')
            ORDER BY pu.nama, s.urutan, s.id_soal
        ")?;
        let v: Vec<JwRow> = st.query_map(rusqlite::params![id_sesi], |r| {
            Ok(JwRow {
                id: r.get(0)?, nim: r.get(1)?, nama: r.get(2)?, jenis: r.get(3)?,
                teks_soal: r.get(4)?, kunci: r.get::<_,Option<String>>(5)?.unwrap_or_default(),
                jawaban: r.get(6)?, skor: r.get(7)?, catatan: r.get(8)?,
                ai_skor: r.get(9)?, ai_feedback: r.get(10)?, ai_status: r.get(11)?,
                ai_error: r.get(12)?, poin: r.get(13)?,
            })
        })?.filter_map(|r| r.ok()).collect();
        Ok(v)
    }).await.unwrap_or_default();

    let belum = daftar.iter().filter(|d| d.skor.is_none()).count();
    let alert = if !msg.is_empty() {
        format!(r#"<div class="alert alert-info">{}</div>"#, db::e(msg))
    } else if belum > 0 {
        format!(r#"<div class="alert alert-warning">{belum} jawaban belum dinilai. Isi skor (0–100) secara manual di bawah.</div>"#)
    } else { String::new() };

    let mut cards = String::new();
    for d in &daftar {
        let skor_val = d.skor.unwrap_or(0);
        let badge = if d.skor.is_none() {
            r#"<span class="badge text-bg-warning">Belum dinilai</span>"#.to_string()
        } else {
            format!(r#"<span class="badge text-bg-success">{}/100</span>"#, skor_val)
        };
        let catatan_html = d.catatan.as_ref().map(|c| format!(
            r#"<div class="text-muted small mt-1">Catatan: {}</div>"#, db::e(c)
        )).unwrap_or_default();
        let ai_html = match (d.ai_status.as_deref(), d.ai_skor) {
            (Some("ready"), Some(score)) => format!(
                r#"<div class="alert alert-info py-2 mt-2 mb-2"><strong>Saran AI: {score}/100</strong><br>{}</div>"#,
                db::e(d.ai_feedback.as_deref().unwrap_or(""))
            ),
            (Some("processing"), _) => {
                r#"<div class="text-muted small mt-2">AI sedang memeriksa jawaban...</div>"#.to_string()
            }
            (Some("error"), _) => format!(
                r#"<div class="alert alert-warning py-2 mt-2 mb-2">AI belum berhasil memeriksa: {}</div>"#,
                db::e(d.ai_error.as_deref().unwrap_or("Kesalahan tidak diketahui"))
            ),
            _ => String::new(),
        };
        let kunci_label = if d.jenis == "uraian" { "Rubrik" } else { "Kunci" };
        let nilai_awal = d.skor.or(d.ai_skor).unwrap_or(0);
        let tombol_label = if d.skor.is_none() && d.ai_skor.is_some() {
            "Setujui / simpan skor"
        } else {
            "Simpan skor"
        };
        cards += &format!(r#"<div class="card border-0 shadow-sm mb-3">
  <div class="card-body">
    <div class="d-flex justify-content-between mb-2">
      <span class="fw-semibold small">{nama} ({nim})</span>
      <div>{badge} <span class="text-muted small">{poin:.1} poin</span></div>
    </div>
    <p class="small text-muted mb-1">{teks}</p>
    <p class="mb-1">{kunci_label}: <span class="text-success fw-semibold">{kunci}</span></p>
    <p class="mb-2">Jawaban: <strong>{jawaban}</strong>{catatan}</p>
    {ai_html}
    <form method="post" class="d-flex gap-2 align-items-center">
      <label class="small mb-0">Skor:</label>
      <input type="number" name="skor" class="form-control form-control-sm"
             style="width:90px" min="0" max="100" value="{skor}" required>
      <input type="hidden" name="id_jawaban" value="{id}">
      <button class="btn btn-sm btn-primary">{tombol_label}</button>
    </form>
  </div>
</div>"#,
            nama=db::e(&d.nama), nim=db::e(&d.nim), poin=d.poin,
            teks=db::e(&d.teks_soal), kunci=db::e(&d.kunci),
            jawaban=db::e(&d.jawaban), catatan=catatan_html,
            ai_html=ai_html, kunci_label=kunci_label,
            badge=badge, skor=if d.skor.is_some() { skor_val } else { nilai_awal },
            id=d.id, tombol_label=tombol_label,
        );
    }
    if cards.is_empty() {
        cards = r#"<div class="alert alert-info">Tidak ada soal isian/uraian di sesi ini.</div>"#.to_string();
    }

    let body = format!(r#"<div class="d-flex justify-content-between align-items-center mb-3">
  <div>
    <h4 class="mb-0">Koreksi Jawaban Isian/Uraian</h4>
    <span class="text-muted small">{judul} · {kode}</span>
  </div>
  <a href="/pengawas/rekap_nilai?id_sesi={id}" class="btn btn-sm btn-outline-secondary">
    <i class="bi bi-arrow-left"></i> Kembali</a>
</div>
{alert}
<div class="alert alert-light border small">Ollama lokal memberi saran nilai otomatis. Skor belum memengaruhi nilai peserta sampai pengawas menyimpan atau menyetujuinya.</div>
{cards}"#,
        judul=db::e(&sesi.judul_ujian), kode=db::e(&sesi.kode_ujian),
        id=id_sesi, alert=alert, cards=cards,
    );

    Html(format!("{}{}{}", layout_open("Nilai Isian","rekap",&sess.username), body, layout_close()))
}

// ── Import Soal dari DOCX ─────────────────────────────────────────────────────

#[derive(Deserialize)]
struct ImportQuery { id_paket: i64 }

async fn soal_import_get(
    State(state): State<AppState>,
    AuthPengawas(sess): AuthPengawas,
    Query(q): Query<ImportQuery>,
) -> impl IntoResponse {
    let paket = db::paket::find_owned(&state.db, q.id_paket, sess.id_pengawas).await.unwrap_or(None);
    if paket.is_none() {
        return Redirect::to("/pengawas/bank_soal").into_response();
    }
    let paket = paket.unwrap();
    let jml = db::soal::count_by_paket(&state.db, q.id_paket).await.unwrap_or(0);
    let sisa = 256 - jml;

    let body = format!(r#"<div class="d-flex align-items-center gap-2 mb-3">
  <a href="/pengawas/bank_soal?id_paket={id}" class="btn btn-sm btn-outline-secondary"><i class="bi bi-arrow-left"></i></a>
  <h5 class="mb-0">Import Soal dari DOCX — {judul}</h5>
</div>
<div class="card border-0 shadow-sm" style="max-width:580px">
  <div class="card-body p-4">
    <div class="alert alert-info small mb-3">
      <strong>Format DOCX:</strong><br>
      Awali tiap soal dengan nomor dan jenis, misalnya <code>1. [PGK] Teks soal</code>.
      Jenis yang didukung: PG, PGK, BS, ISIAN, URAIAN. Tanpa penanda jenis, soal dianggap PG.<br>
      Opsi PG/PGK memakai label berurutan (<code>A.</code>, <code>B.</code>, …, <code>AA.</code>).
      PG memakai satu kunci; PGK menerima beberapa label dipisahkan koma.<br>
      BS: <code>Kunci: Benar</code>/<code>Salah</code>; Isian: <code>Kunci: jawaban</code>;
      Uraian: <code>Rubrik: pedoman penilaian</code>.
      Tersisa <strong>{sisa}</strong> slot soal di paket ini.
    </div>
    <form method="post" enctype="multipart/form-data" action="/pengawas/soal_import?id_paket={id}">
      <div class="mb-3">
        <label class="form-label fw-semibold">Pilih File DOCX</label>
        <input type="file" name="docx" class="form-control" accept=".docx" required>
      </div>
      <button class="btn btn-primary"><i class="bi bi-upload"></i> Parse &amp; Preview</button>
      <a href="/pengawas/bank_soal?id_paket={id}" class="btn btn-outline-secondary ms-2">Batal</a>
    </form>
  </div>
</div>"#,
        id = q.id_paket,
        judul = db::e(&paket.judul_ujian),
        sisa = sisa,
    );

    Html(format!("{}{}{}", layout_open("Import Soal", "bank", &sess.username), body, layout_close())).into_response()
}

async fn soal_import_post(
    State(state): State<AppState>,
    AuthPengawas(sess): AuthPengawas,
    Query(q): Query<ImportQuery>,
    mut multipart: Multipart,
) -> impl IntoResponse {
    let paket = db::paket::find_owned(&state.db, q.id_paket, sess.id_pengawas).await.unwrap_or(None);
    if paket.is_none() {
        return Redirect::to("/pengawas/bank_soal").into_response();
    }
    let paket = paket.unwrap();

    // Baca file DOCX dari multipart
    let mut docx_bytes: Vec<u8> = Vec::new();
    while let Ok(Some(field)) = multipart.next_field().await {
        if field.name() == Some("docx") {
            if let Ok(data) = field.bytes().await {
                docx_bytes = data.to_vec();
            }
            break;
        }
    }

    if docx_bytes.is_empty() {
        return render_import_error(&sess, q.id_paket, &paket.judul_ujian, "File tidak terbaca.").into_response();
    }

    // Parse DOCX (ZIP berisi word/document.xml)
    let soal_parsed = match parse_docx_bytes(&docx_bytes) {
        Ok(list) => list,
        Err(e) => return render_import_error(&sess, q.id_paket, &paket.judul_ujian, &e).into_response(),
    };

    if soal_parsed.is_empty() {
        return render_import_error(
            &sess, q.id_paket, &paket.judul_ujian,
            "Tidak ada soal terdeteksi. Periksa nomor soal dan penanda jenis pada template DOCX."
        ).into_response();
    }

    let jml_ada = db::soal::count_by_paket(&state.db, q.id_paket).await.unwrap_or(0);
    let sisa = (256 - jml_ada) as usize;
    let to_import = &soal_parsed[..soal_parsed.len().min(sisa)];

    if to_import.is_empty() {
        return render_import_error(&sess, q.id_paket, &paket.judul_ujian, "Paket sudah penuh (maks 256 soal).").into_response();
    }

    // Render preview untuk konfirmasi
    let mut preview_html = String::new();
    for (i, s) in to_import.iter().enumerate() {
        let validasi = s.validasi();
        let warn = validasi.err().map(|pesan| format!(
            r#"<span class="badge bg-danger ms-1">Tidak valid: {}</span>"#,
            db::e(pesan),
        )).unwrap_or_default();
        let options_html: String = s.pilihan.iter().enumerate().map(|(index, text)| {
            format!(r#"<div class="col-md-6">{label}. {text}</div>"#,
                label=crate::models::soal::label_pilihan(index), text=db::e(text))
        }).collect();

        preview_html += &format!(r#"<div class="card border-0 shadow-sm mb-2">
  <div class="card-body p-3">
    <div class="d-flex align-items-start justify-content-between mb-2">
      <span class="fw-semibold">{n}. <span class="badge text-bg-info">{jenis}</span> {teks} {warn}</span>
    </div>
    <div class="row g-1 small mb-2">
      {opsi}
    </div>
    <div class="small">Kunci / rubrik: <strong>{kunci}</strong>
      <span class="ms-2 text-muted">Poin: <input type="number" name="poin[{i}]" value="1" min="0.01" max="999" step="0.01" style="width:70px" class="form-control form-control-sm d-inline"></span>
    </div>
  </div>
</div>"#,
            n = i + 1,
            jenis = s.jenis_label(),
            teks = db::e(&s.teks),
            warn = warn,
            opsi = options_html,
            kunci = db::e(&s.kunci),
            i = i,
        );
    }

    // Encode soal ke hidden JSON untuk submit
    let json = serde_json::to_string(to_import).unwrap_or_default();
    let json_b64 = base64::engine::general_purpose::STANDARD.encode(&json);

    let total = to_import.len();
    let body = format!(r#"<div class="d-flex align-items-center gap-2 mb-3">
  <a href="/pengawas/soal_import?id_paket={id}" class="btn btn-sm btn-outline-secondary"><i class="bi bi-arrow-left"></i></a>
  <h5 class="mb-0">Preview — {total} Soal Terdeteksi</h5>
</div>
<form method="post" action="/pengawas/soal_import_simpan?id_paket={id}">
  <input type="hidden" name="data" value="{data}">
  <div class="d-flex justify-content-between align-items-center mb-3">
    <span class="text-muted small">Periksa soal, ubah poin bila perlu, lalu klik Simpan.</span>
    <button class="btn btn-primary"><i class="bi bi-save"></i> Simpan {total} Soal</button>
  </div>
  {preview}
  <div class="text-end mt-3">
    <button class="btn btn-primary"><i class="bi bi-save"></i> Simpan {total} Soal</button>
  </div>
</form>"#,
        id = q.id_paket,
        total = total,
        data = db::e(&json_b64),
        preview = preview_html,
    );

    Html(format!("{}{}{}", layout_open("Preview Import", "bank", &sess.username), body, layout_close())).into_response()
}

fn render_import_error(sess: &crate::middleware::session::SessionPengawas, id_paket: i64, judul: &str, err: &str) -> Html<String> {
    let body = format!(r#"<div class="d-flex align-items-center gap-2 mb-3">
  <a href="/pengawas/soal_import?id_paket={id}" class="btn btn-sm btn-outline-secondary"><i class="bi bi-arrow-left"></i></a>
  <h5 class="mb-0">Import Soal — {judul}</h5>
</div>
<div class="alert alert-danger"><i class="bi bi-exclamation-triangle-fill"></i> {err}</div>"#,
        id = id_paket, judul = db::e(judul), err = db::e(err),
    );
    Html(format!("{}{}{}", layout_open("Import Soal", "bank", sess.username.as_str()), body, layout_close()))
}

// ── Simpan hasil import ───────────────────────────────────────────────────────

#[allow(dead_code)]
#[derive(Deserialize)]
struct ImportSimpanForm {
    data: String,
    // poin[0], poin[1], ... dikirim sebagai field terpisah tapi tidak bisa
    // di-deserialize langsung — kita baca via HashMap
}

pub fn router_import() -> axum::Router<crate::AppState> {
    axum::Router::new()
        .route("/pengawas/soal_import_simpan", axum::routing::post(soal_import_simpan))
}

async fn soal_import_simpan(
    State(state): State<AppState>,
    AuthPengawas(sess): AuthPengawas,
    Query(q): Query<ImportQuery>,
    Form(fields): Form<HashMap<String, String>>,
) -> impl IntoResponse {
    let paket = db::paket::find_owned(&state.db, q.id_paket, sess.id_pengawas).await.unwrap_or(None);
    if paket.is_none() {
        return Redirect::to("/pengawas/bank_soal").into_response();
    }

    let data_b64 = match fields.get("data") {
        Some(d) => d.clone(),
        None => return Redirect::to(&format!("/pengawas/bank_soal?id_paket={}", q.id_paket)).into_response(),
    };

    let json = match base64::engine::general_purpose::STANDARD.decode(&data_b64) {
        Ok(b) => String::from_utf8(b).unwrap_or_default(),
        Err(_) => return Redirect::to(&format!("/pengawas/bank_soal?id_paket={}", q.id_paket)).into_response(),
    };

    let soal_list: Vec<SoalParsed> = match serde_json::from_str(&json) {
        Ok(v) => v,
        Err(_) => return Redirect::to(&format!("/pengawas/bank_soal?id_paket={}", q.id_paket)).into_response(),
    };

    let id_paket = q.id_paket;
    let mut berhasil = 0;
    for (i, s) in soal_list.iter().enumerate() {
        if s.validasi().is_err() { continue; }
        let poin: f64 = fields.get(&format!("poin[{}]", i))
            .and_then(|v| v.replace(',', ".").parse().ok())
            .unwrap_or(1.0);
        if !(0.01..=999.0).contains(&poin) { continue; }

        let mut opsi_db = vec![String::new(); 5];
        let pilihan = if matches!(s.jenis.as_str(), "pg" | "pgk") {
            for (index, option) in s.pilihan.iter().take(5).enumerate() {
                opsi_db[index] = option.clone();
            }
            s.pilihan.clone()
        } else {
            if s.jenis == "bs" {
                opsi_db[0] = "Benar".to_string();
                opsi_db[1] = "Salah".to_string();
            }
            Vec::new()
        };
        let (kunci_jawaban, kunci_teks) = match s.jenis.as_str() {
            "pg" | "bs" => (s.kunci.clone(), String::new()),
            "pgk" => ("M".to_string(), s.kunci.clone()),
            "isian" => ("I".to_string(), s.kunci.clone()),
            "uraian" => ("U".to_string(), s.kunci.clone()),
            _ => continue,
        };
        match db::soal::save_form(
            &state.db,
            id_paket,
            None,
            s.jenis.clone(),
            s.teks.clone(),
            opsi_db[0].clone(),
            opsi_db[1].clone(),
            opsi_db[2].clone(),
            opsi_db[3].clone(),
            opsi_db[4].clone(),
            kunci_jawaban,
            kunci_teks,
            poin,
            pilihan,
        ).await {
            Ok(_) => berhasil += 1,
            Err(e) => tracing::error!("gagal menyimpan soal DOCX pada paket {}: {}", id_paket, e),
        }
    }
    if let Err(e) = db::sync_jumlah_soal(&state.db, id_paket).await {
        tracing::error!("gagal memperbarui jumlah soal paket {} setelah import: {}", id_paket, e);
    }

    Redirect::to(&format!("/pengawas/bank_soal?id_paket={}&imported={}", id_paket, berhasil)).into_response()
}

// ── Struct soal hasil parse ───────────────────────────────────────────────────

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
struct SoalParsed {
    jenis: String,
    teks: String,
    pilihan: Vec<String>,
    kunci: String,
}

impl SoalParsed {
    fn validasi(&self) -> Result<(), &'static str> {
        if self.teks.trim().is_empty() {
            return Err("Teks soal kosong.");
        }

        match self.jenis.as_str() {
            "pg" => {
                if self.pilihan.len() < 2 { return Err("PG membutuhkan minimal dua opsi."); }
                let labels: Vec<String> = (0..self.pilihan.len())
                    .map(crate::models::soal::label_pilihan)
                    .collect();
                if !labels.iter().any(|label| label == &self.kunci) {
                    return Err("Kunci PG harus berupa satu label opsi yang tersedia.");
                }
            }
            "pgk" => {
                if self.pilihan.len() < 2 { return Err("PG Kompleks membutuhkan minimal dua opsi."); }
                let labels: Vec<String> = (0..self.pilihan.len())
                    .map(crate::models::soal::label_pilihan)
                    .collect();
                let keys: Vec<&str> = self.kunci.split(',').map(str::trim).collect();
                if keys.is_empty() || keys.iter().any(|key| key.is_empty()
                    || !labels.iter().any(|label| label == key))
                    || keys.iter().collect::<std::collections::HashSet<_>>().len() != keys.len()
                {
                    return Err("Kunci PG Kompleks harus berisi label opsi yang tersedia.");
                }
            }
            "bs" => {
                if !["B", "S"].contains(&self.kunci.as_str()) {
                    return Err("Kunci Benar/Salah harus Benar atau Salah.");
                }
            }
            "isian" => {
                if self.kunci.trim().is_empty() { return Err("Kunci Isian wajib diisi."); }
            }
            "uraian" => {
                if self.kunci.trim().is_empty() { return Err("Rubrik Uraian wajib diisi."); }
            }
            _ => return Err("Jenis soal tidak didukung."),
        }
        Ok(())
    }

    fn jenis_label(&self) -> &'static str {
        match self.jenis.as_str() {
            "pg" => "Pilihan Ganda",
            "pgk" => "PG Kompleks",
            "bs" => "Benar/Salah",
            "isian" => "Isian",
            "uraian" => "Uraian",
            _ => "Tidak dikenal",
        }
    }
}

// ── Parser DOCX ───────────────────────────────────────────────────────────────

fn parse_docx_bytes(data: &[u8]) -> Result<Vec<SoalParsed>, String> {
    use std::io::Read;
    // DOCX = ZIP, ambil word/document.xml
    let cursor = std::io::Cursor::new(data);
    let mut zip = zip::ZipArchive::new(cursor)
        .map_err(|e| format!("Bukan file DOCX yang valid: {e}"))?;

    let xml = {
        let mut entry = zip.by_name("word/document.xml")
            .map_err(|_| "File document.xml tidak ditemukan di dalam DOCX.".to_string())?;
        let mut buf = String::new();
        entry.read_to_string(&mut buf).map_err(|e| format!("Gagal baca XML: {e}"))?;
        buf
    };

    // Ekstrak teks dari XML dengan menghapus semua tag
    let teks_bersih = xml_to_lines(&xml);
    parse_lines_to_soal(&teks_bersih)
}

/// Ekstrak baris teks dari XML DOCX — setiap <w:p> jadi satu baris
fn xml_to_lines(xml: &str) -> Vec<String> {
    let mut lines = Vec::new();
    let mut current = String::new();
    let mut in_tag = false;

    // Proses karakter per karakter
    for ch in xml.chars() {
        match ch {
            '<' => { in_tag = true; }
            '>' => {
                in_tag = false;
                // Deteksi penutup paragraf </w:p> → flush baris
            }
            _ if !in_tag => { current.push(ch); }
            _ => {}
        }
    }

    // Cara lebih andal: split per </w:p> lalu strip semua tag dari tiap segmen
    for para in xml.split("</w:p>") {
        let bersih = strip_xml_tags(para);
        let bersih = bersih.trim().to_string();
        if !bersih.is_empty() {
            lines.push(bersih);
        }
    }
    lines
}

fn strip_xml_tags(s: &str) -> String {
    let mut out = String::new();
    let mut in_tag = false;
    for ch in s.chars() {
        match ch {
            '<' => { in_tag = true; }
            '>' => { in_tag = false; }
            _ if !in_tag => { out.push(ch); }
            _ => {}
        }
    }
    // Decode entitas XML umum
    out.replace("&amp;", "&")
       .replace("&lt;", "<")
       .replace("&gt;", ">")
       .replace("&quot;", "\"")
       .replace("&apos;", "'")
       .replace("&#xD;", "")
       .replace("&#x9;", "\t")
}

/// Parse baris teks menjadi soal-soal dengan jenis yang didukung
fn parse_lines_to_soal(lines: &[String]) -> Result<Vec<SoalParsed>, String> {
    let mut soal_list: Vec<SoalParsed> = Vec::new();
    let mut current: Option<SoalParsed> = None;

    for line in lines {
        let line = line.trim();
        if line.is_empty() { continue; }

        // Deteksi nomor soal: "1." "1)" "No.1" "Soal 1"
        if let Some(sisa) = ambil_nomor_soal(line) {
            if let Some(s) = current.take() {
                if !s.teks.is_empty() { soal_list.push(s); }
            }
            let (jenis, teks) = ambil_jenis_soal(sisa)?;
            current = Some(SoalParsed {
                jenis,
                teks,
                pilihan: Vec::new(),
                kunci: String::new(),
            });
            continue;
        }

        // Deteksi opsi berlabel A..Z, AA, AB, dan seterusnya
        if let Some((label, teks)) = ambil_opsi(line) {
            if let Some(ref mut s) = current {
                if !matches!(s.jenis.as_str(), "pg" | "pgk") {
                    return Err(format!("Opsi pilihan tidak berlaku untuk soal {}.", s.jenis_label()));
                }
                let expected = crate::models::soal::label_pilihan(s.pilihan.len());
                if label != expected {
                    return Err(format!("Label opsi harus berurutan; diharapkan {expected}."));
                }
                s.pilihan.push(teks.to_string());
            }
            continue;
        }

        // Deteksi kunci atau rubrik
        if let Some(k) = ambil_kunci(line) {
            if let Some(ref mut s) = current {
                let k = match s.jenis.as_str() {
                    "pg" => k.trim().to_uppercase(),
                    "pgk" => k.split(',').map(|key| key.trim().to_uppercase())
                        .filter(|key| !key.is_empty()).collect::<Vec<_>>().join(","),
                    "bs" => match k.trim().to_lowercase().as_str() {
                        "benar" | "b" => "B".to_string(),
                        "salah" | "s" => "S".to_string(),
                        _ => k.trim().to_uppercase(),
                    },
                    _ => k.trim().to_string(),
                };
                if s.jenis == "pgk" && !s.kunci.is_empty() && !k.is_empty() {
                    s.kunci.push(',');
                }
                s.kunci.push_str(&k);
            }
            continue;
        }

        if let Some(ref mut s) = current {
            if s.jenis == "uraian" && !s.kunci.is_empty() {
                s.kunci.push(' ');
                s.kunci.push_str(line);
            } else if s.pilihan.is_empty() && s.kunci.is_empty() {
                if !s.teks.is_empty() { s.teks.push(' '); }
                s.teks.push_str(line);
            } else if matches!(s.jenis.as_str(), "pg" | "pgk") && s.kunci.is_empty() {
                if let Some(last) = s.pilihan.last_mut() {
                    last.push(' ');
                    last.push_str(line);
                }
            }
        }
    }

    // Flush soal terakhir
    if let Some(s) = current {
        if !s.teks.is_empty() { soal_list.push(s); }
    }

    Ok(soal_list)
}

fn ambil_nomor_soal(line: &str) -> Option<&str> {
    // Pola: "1. " "1) " "1 . " — nomor diikuti titik/tutup kurung lalu spasi
    let mut chars = line.chars();
    let mut digits = 0;
    while let Some(c) = chars.next() {
        if c.is_ascii_digit() { digits += 1; }
        else if (c == '.' || c == ')') && digits > 0 {
            let rest = line[digits + 1..].trim_start();
            if !rest.is_empty() && digits <= 3 {
                return Some(rest);
            }
            break;
        } else { break; }
    }
    None
}

fn ambil_jenis_soal(teks: &str) -> Result<(String, String), String> {
    let teks = teks.trim();
    if !teks.starts_with('[') {
        return Ok(("pg".to_string(), teks.to_string()));
    }
    let akhir = teks.find(']').ok_or_else(|| "Penanda jenis soal tidak lengkap.".to_string())?;
    let jenis = match teks[1..akhir].trim().to_uppercase().as_str() {
        "PG" | "PILIHAN GANDA" => "pg",
        "PGK" | "PG KOMPLEKS" => "pgk",
        "BS" | "BENAR/SALAH" | "BENAR-SALAH" => "bs",
        "ISIAN" | "ISIAN SINGKAT" => "isian",
        "URAIAN" => "uraian",
        _ => return Err(format!("Jenis soal DOCX tidak dikenal: [{}].", &teks[1..akhir])),
    };
    Ok((jenis.to_string(), teks[akhir + 1..].trim().to_string()))
}

fn ambil_opsi(line: &str) -> Option<(String, &str)> {
    let sep = line.find(|ch| ch == '.' || ch == ')')?;
    let label = &line[..sep];
    if label.is_empty() || !label.chars().all(|ch| ch.is_ascii_alphabetic()) { return None; }
    let rest = line[sep + 1..].trim_start();
    if rest.is_empty() { return None; }
    Some((label.to_uppercase(), rest))
}

fn ambil_kunci(line: &str) -> Option<&str> {
    let lower = line.to_lowercase();
    for prefix in &["kunci jawaban:", "kunci:", "jawaban:", "answer:", "key:", "rubrik:"] {
        if lower.starts_with(prefix) {
            return Some(line[prefix.len()..].trim());
        }
    }
    None
}

#[cfg(test)]
mod docx_import_tests {
    use super::*;

    #[test]
    fn downloaded_templates_parse_into_valid_supported_question_types() {
        let pg = parse_docx_bytes(&build_docx(TEMPLATE_PG)).unwrap();
        assert_eq!(pg.len(), 3);
        assert_eq!(pg[0].jenis, "pg");
        assert_eq!(pg[0].pilihan.len(), 6);
        assert!(pg.iter().all(|soal| soal.validasi().is_ok()));

        let lengkap = parse_docx_bytes(&build_docx(TEMPLATE_LENGKAP)).unwrap();
        assert_eq!(
            lengkap.iter().map(|soal| soal.jenis.as_str()).collect::<Vec<_>>(),
            ["pg", "bs", "pgk", "isian", "uraian"],
        );
        assert!(lengkap.iter().all(|soal| soal.validasi().is_ok()));
    }

    #[test]
    fn pgk_keys_and_answer_text_are_parsed_by_type() {
        let lines = [
            "1. [PGK] Pilih semua jawaban benar",
            "A. Opsi pertama",
            "B. Opsi kedua",
            "C. Opsi ketiga",
            "Kunci: a, C",
            "2. [BS] Contoh pernyataan",
            "Kunci: Salah",
            "3. [ISIAN] Ibu kota Indonesia",
            "Kunci: Jakarta",
            "4. [URAIAN] Jelaskan jawaban",
            "Rubrik: Menyebutkan alasan yang tepat",
        ].iter().map(|line| line.to_string()).collect::<Vec<_>>();

        let parsed = parse_lines_to_soal(&lines).unwrap();

        assert_eq!(parsed[0].kunci, "A,C");
        assert_eq!(parsed[1].kunci, "S");
        assert_eq!(parsed[2].kunci, "Jakarta");
        assert_eq!(parsed[3].kunci, "Menyebutkan alasan yang tepat");
        assert!(parsed.iter().all(|soal| soal.validasi().is_ok()));
    }

    #[test]
    fn unmarked_legacy_questions_remain_pg_and_invalid_labels_are_rejected() {
        let legacy = vec![
            "1. Soal lama".to_string(),
            "A. Opsi satu".to_string(),
            "B. Opsi dua".to_string(),
            "Kunci: B".to_string(),
        ];
        let parsed = parse_lines_to_soal(&legacy).unwrap();
        assert_eq!(parsed[0].jenis, "pg");
        assert!(parsed[0].validasi().is_ok());

        let bad_type = vec!["1. [MATCH] Jangan didukung".to_string()];
        assert!(parse_lines_to_soal(&bad_type).is_err());
    }
}
