use axum::{
    extract::State,
    response::{Html, IntoResponse, Redirect},
    routing::{get},
    Form, Router,
};
use axum_extra::extract::cookie::{Key, PrivateCookieJar};
use serde::Deserialize;
use crate::{AppState, db, middleware::session::*};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/", get(index))
        .route("/pengawas/login", get(login_get).post(login_post))
        .route("/pengawas/logout", get(logout))
        .route("/pengawas/lupa_password", get(lupa_get).post(lupa_post))
}

async fn index() -> impl IntoResponse {
    Redirect::to("/pengawas/login")
}

async fn login_get(jar: PrivateCookieJar<Key>) -> impl IntoResponse {
    if get_pengawas_session(&jar).is_some() {
        return Redirect::to("/pengawas/dashboard").into_response();
    }
    Html(login_html("", "")).into_response()
}

#[derive(Deserialize)]
pub struct LoginForm {
    username: String,
    password: String,
}

async fn login_post(
    State(state): State<AppState>,
    jar: PrivateCookieJar<Key>,
    Form(form): Form<LoginForm>,
) -> impl IntoResponse {
    if let Some(pengawas) = db::pengawas::find_by_username(&state.db, form.username.clone()).await.unwrap_or(None) {
        if bcrypt::verify(&form.password, &pengawas.password).unwrap_or(false) {
            let sess = SessionPengawas::from(&pengawas);
            let jar = set_pengawas_cookie(jar, &sess);
            return (jar, Redirect::to("/pengawas/dashboard")).into_response();
        }
    }
    Html(login_html("Username atau password salah.", &form.username)).into_response()
}

async fn logout(jar: PrivateCookieJar<Key>) -> impl IntoResponse {
    let jar = clear_pengawas_cookie(jar);
    (jar, Redirect::to("/pengawas/login"))
}

fn login_html(error: &str, username: &str) -> String {
    let err_html = if error.is_empty() {
        String::new()
    } else {
        format!(r#"<div class="alert alert-danger py-2 small">{}</div>"#, db::e(error))
    };
    format!(r#"<!DOCTYPE html>
<html lang="id">
<head>
<meta charset="UTF-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>Login Pengawas — CBT</title>
<link rel="stylesheet" href="/static/vendor/bootstrap.css">
<link rel="stylesheet" href="/static/vendor/bootstrap-icons.css">
<link rel="stylesheet" href="/static/css/style.css">
</head>
<body class="bg-primary bg-gradient">
<div class="login-wrap">
  <div class="login-card">
    <div class="card shadow-lg border-0">
      <div class="card-body p-5">
        <div class="text-center mb-4">
          <i class="bi bi-clipboard2-check fs-1 text-primary"></i>
          <h4 class="fw-bold mt-2">Login Pengawas</h4>
          <p class="text-muted small">Aplikasi CBT Berbasis Komputer</p>
        </div>
        {err_html}
        <form method="post">
          <div class="mb-3">
            <label class="form-label">Username</label>
            <input name="username" class="form-control" autofocus required value="{username}">
          </div>
          <div class="mb-4">
            <label class="form-label">Password</label>
            <input name="password" type="password" class="form-control" required>
          </div>
          <button class="btn btn-primary w-100">Masuk</button>
        </form>
        <div class="text-center mt-3">
          <a href="/pengawas/lupa_password" class="small text-muted">Lupa password?</a>
        </div>
      </div>
    </div>
  </div>
</div>
</body>
</html>"#,
        err_html = err_html,
        username = db::e(username),
    )
}

// ── Lupa password ─────────────────────────────────────────────────────────────

#[derive(Deserialize)]
pub struct LupaForm {
    aksi: String,
    username: Option<String>,
    kode_reset: Option<String>,
    pw_baru: Option<String>,
    pw_konfirm: Option<String>,
}

async fn lupa_get() -> impl IntoResponse {
    Html(lupa_html("cari", "", ""))
}

async fn lupa_post(
    State(state): State<AppState>,
    Form(form): Form<LupaForm>,
) -> impl IntoResponse {
    match form.aksi.as_str() {
        "cari" => {
            let username = form.username.unwrap_or_default().trim().to_string();
            let kode = form.kode_reset.unwrap_or_default().trim().to_uppercase();
            if username.is_empty() || kode.is_empty() {
                return Html(lupa_html("cari", "Username dan kode reset wajib diisi.", "")).into_response();
            }
            if let Some(p) = db::pengawas::find_by_username(&state.db, username.clone()).await.unwrap_or(None) {
                if p.kode_reset.as_deref().map(|k| k.to_uppercase()) == Some(kode) {
                    let token = format!("reset_{}", p.id_pengawas);
                    return Html(lupa_html_set(&token, "")).into_response();
                }
            }
            Html(lupa_html("cari", "Username atau kode reset tidak ditemukan.", "")).into_response()
        }
        "set_password" => {
            let token = form.username.unwrap_or_default(); // reuse field as token
            let pw_baru = form.pw_baru.unwrap_or_default();
            let pw_konfirm = form.pw_konfirm.unwrap_or_default();
            if pw_baru.len() < 8 {
                return Html(lupa_html_set(&token, "Password baru minimal 8 karakter.")).into_response();
            }
            if pw_baru != pw_konfirm {
                return Html(lupa_html_set(&token, "Konfirmasi password tidak sama.")).into_response();
            }
            if let Some(id_str) = token.strip_prefix("reset_") {
                if let Ok(id) = id_str.parse::<i64>() {
                    if let Ok(hash) = bcrypt::hash(&pw_baru, 12) {
                        let _ = db::pengawas::update_password(&state.db, id, hash).await;
                        let _ = db::pengawas::update_kode_reset(&state.db, id, None).await;
                        return Redirect::to("/pengawas/login").into_response();
                    }
                }
            }
            Html(lupa_html("cari", "Sesi tidak valid. Ulangi dari awal.", "")).into_response()
        }
        _ => Redirect::to("/pengawas/login").into_response(),
    }
}

fn lupa_html(tahap: &str, error: &str, _username: &str) -> String {
    let err_html = if error.is_empty() {
        String::new()
    } else {
        format!(r#"<div class="alert alert-danger py-2 small">{}</div>"#, db::e(error))
    };
    let form_html = if tahap == "cari" {
        format!(r#"<form method="post">
          <input type="hidden" name="aksi" value="cari">
          <div class="mb-3"><label class="form-label">Username</label>
            <input name="username" class="form-control" autofocus required></div>
          <div class="mb-4"><label class="form-label">Kode Reset</label>
            <input name="kode_reset" class="form-control font-monospace text-uppercase" required>
            <div class="form-text">Kode reset tersedia di halaman Profil pengawas.</div></div>
          <button class="btn btn-primary w-100">Verifikasi</button>
        </form>"#)
    } else {
        String::new()
    };
    format!(r#"<!DOCTYPE html><html lang="id"><head>
<meta charset="UTF-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>Lupa Password — CBT</title>
<link rel="stylesheet" href="/static/vendor/bootstrap.css">
<link rel="stylesheet" href="/static/vendor/bootstrap-icons.css">
<link rel="stylesheet" href="/static/css/style.css">
</head><body class="bg-primary bg-gradient">
<div class="login-wrap"><div class="login-card"><div class="card shadow-lg border-0">
<div class="card-body p-5">
<div class="text-center mb-4"><i class="bi bi-shield-lock fs-1 text-primary"></i>
<h4 class="fw-bold mt-2">Lupa Password</h4></div>
{err_html}{form_html}
<div class="text-center mt-3"><a href="/pengawas/login" class="small text-muted">Kembali ke Login</a></div>
</div></div></div></div></body></html>"#,
        err_html = err_html,
        form_html = form_html,
    )
}

fn lupa_html_set(token: &str, error: &str) -> String {
    let err_html = if error.is_empty() {
        String::new()
    } else {
        format!(r#"<div class="alert alert-danger py-2 small">{}</div>"#, db::e(error))
    };
    format!(r#"<!DOCTYPE html><html lang="id"><head>
<meta charset="UTF-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>Atur Password Baru — CBT</title>
<link rel="stylesheet" href="/static/vendor/bootstrap.css">
<link rel="stylesheet" href="/static/vendor/bootstrap-icons.css">
<link rel="stylesheet" href="/static/css/style.css">
</head><body class="bg-primary bg-gradient">
<div class="login-wrap"><div class="login-card"><div class="card shadow-lg border-0">
<div class="card-body p-5">
<div class="text-center mb-4"><h4 class="fw-bold">Atur Password Baru</h4></div>
{err_html}
<form method="post">
  <input type="hidden" name="aksi" value="set_password">
  <input type="hidden" name="username" value="{token}">
  <div class="mb-3"><label class="form-label">Password Baru</label>
    <input type="password" name="pw_baru" class="form-control" required minlength="8" autofocus></div>
  <div class="mb-4"><label class="form-label">Konfirmasi</label>
    <input type="password" name="pw_konfirm" class="form-control" required minlength="8"></div>
  <button class="btn btn-success w-100">Simpan Password Baru</button>
</form>
<div class="text-center mt-3"><a href="/pengawas/login" class="small text-muted">Kembali</a></div>
</div></div></div></div></body></html>"#,
        err_html = err_html,
        token = token,
    )
}
