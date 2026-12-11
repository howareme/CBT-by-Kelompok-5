use axum::{
    extract::{Query, State},
    response::{Html, IntoResponse, Redirect},
    routing::{get},
    Form, Router,
};
use axum_extra::extract::cookie::{Key, PrivateCookieJar};
use serde::Deserialize;
use crate::{AppState, db, middleware::auth::AuthPeserta, middleware::session::*};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/peserta/login", get(login_get).post(login_post))
        .route("/peserta/logout", get(logout))
        .route("/peserta/konfirmasi", get(konfirmasi))
        .route("/peserta/ujian", get(ujian))
        .route("/peserta/hasil", get(hasil))
}

fn base_head(title: &str) -> String {
    format!(r#"<!DOCTYPE html>
<html lang="id"><head>
<meta charset="UTF-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>{title} — CBT</title>
<link rel="stylesheet" href="/static/vendor/bootstrap.css">
<link rel="stylesheet" href="/static/vendor/bootstrap-icons.css">
<link rel="stylesheet" href="/static/css/style.css">
</head>"#, title = db::e(title))
}

// ── Login ─────────────────────────────────────────────────────────────────────

#[derive(Deserialize)]
struct LoginQuery { kode: Option<String> }

async fn login_get(
    jar: PrivateCookieJar<Key>,
    Query(q): Query<LoginQuery>,
) -> impl IntoResponse {
    if get_peserta_session(&jar).is_some() {
        return Redirect::to("/peserta/konfirmasi").into_response();
    }
    let kode = q.kode.unwrap_or_default().to_uppercase();
    Html(login_html("", "", "", &kode)).into_response()
}

#[derive(Deserialize)]
struct LoginForm {
    nim: String,
    nama: String,
    kode_ujian: String,
}

async fn login_post(
    State(state): State<AppState>,
    jar: PrivateCookieJar<Key>,
    Form(form): Form<LoginForm>,
) -> impl IntoResponse {
    let nim = form.nim.trim().to_string();
    let nama = form.nama.trim().to_string();
    let kode = form.kode_ujian.trim().to_uppercase();

    if nim.is_empty() || nama.is_empty() || kode.is_empty() {
        return Html(login_html("Semua field wajib diisi.", &nim, &nama, &kode)).into_response();
    }

    let sesi = db::sesi::find_by_kode_aktif(&state.db, kode.clone()).await.unwrap_or(None);
    if sesi.is_none() {
        return Html(login_html("Kode ujian tidak valid atau sesi sudah berakhir.", &nim, &nama, &kode)).into_response();
    }
    let sesi = sesi.unwrap();

    // Find or create peserta
    let existing = db::peserta::find_by_nim_sesi(&state.db, nim.clone(), sesi.id_sesi).await.unwrap_or(None);
    let peserta = if let Some(p) = existing {
        p
    } else {
        let id = db::peserta::insert(&state.db, sesi.id_sesi, nim.clone(), nama.clone()).await.unwrap_or(0);
        db::peserta::find(&state.db, id).await.unwrap_or(None).unwrap_or_else(|| {
            crate::models::peserta::PesertaUjian {
                id_peserta: id, id_sesi: sesi.id_sesi,
                nim, nama, status_pengerjaan: "belum".to_string(),
                status_pelanggaran: "hijau".to_string(),
                jumlah_pelanggaran: 0, sisa_waktu: 0,
                waktu_mulai: None, waktu_terakhir_aktif: None,
                catatan_pengawas: None, total_waktu_terpental: 0,
            }
        })
    };

    let sess = SessionPeserta::new(&peserta, &sesi);
    let jar = set_peserta_cookie(jar, &sess);
    (jar, Redirect::to("/peserta/konfirmasi")).into_response()
}

async fn logout(jar: PrivateCookieJar<Key>) -> impl IntoResponse {
    let jar = clear_peserta_cookie(jar);
    (jar, Redirect::to("/peserta/login"))
}

fn login_html(error: &str, nim: &str, nama: &str, kode: &str) -> String {
    let err_html = if error.is_empty() { String::new() }
        else { format!(r#"<div class="alert alert-danger py-2 small">{}</div>"#, db::e(error)) };
    format!(r#"{head}<body class="bg-primary bg-gradient">
<div class="login-wrap"><div class="login-card"><div class="card shadow-lg border-0">
  <div class="card-body p-5">
    <div class="text-center mb-4">
      <i class="bi bi-clipboard2-check fs-1 text-primary"></i>
      <h4 class="fw-bold mt-2">Masuk Ujian</h4>
      <p class="text-muted small">Masukkan data diri dan kode ujian dari pengawas</p>
    </div>
    {err_html}
    <form method="post">
      <div class="mb-3"><label class="form-label">NIM</label>
        <input name="nim" class="form-control" autofocus required value="{nim}"></div>
      <div class="mb-3"><label class="form-label">Nama Lengkap</label>
        <input name="nama" class="form-control" required value="{nama}"></div>
      <div class="mb-4"><label class="form-label">Kode Ujian</label>
        <input name="kode_ujian" class="form-control text-uppercase font-monospace fw-bold"
               maxlength="8" required placeholder="XXXXXXXX"
               style="letter-spacing:4px;font-size:1.2rem" value="{kode}"></div>
      <button class="btn btn-primary w-100 py-2">Masuk</button>
    </form>
  </div>
</div></div></div>
</body></html>"#,
        head = base_head("Login Ujian"),
        err_html = err_html,
        nim = db::e(nim), nama = db::e(nama), kode = db::e(kode),
    )
}

// ── Konfirmasi ────────────────────────────────────────────────────────────────

async fn konfirmasi(
    State(state): State<AppState>,
    AuthPeserta(mut sess): AuthPeserta,
    jar: PrivateCookieJar<Key>,
) -> impl IntoResponse {
    // Reload peserta from DB
    let peserta = db::peserta::find(&state.db, sess.id_peserta).await.unwrap_or(None);
    if let Some(p) = peserta {
        sess.update_from_peserta(&p);
        let jar = set_peserta_cookie(jar, &sess);

        let warning_banner = if sess.status_pelanggaran != "hijau" {
            let cls = &sess.status_pelanggaran;
            let level_text = cls.to_uppercase();
            let desc = if cls == "merah" {
                "Anda mendapat peringatan MERAH dari pengawas. Harap berhati-hati."
            } else {
                "Anda telah terdeteksi melakukan pelanggaran. Hindari berpindah tab."
            };
            let catatan_html = if let Some(c) = &sess.catatan_pengawas {
                format!(r#"<div class="mt-2 pt-2 border-top border-opacity-25">
<span class="small fw-semibold">Catatan pengawas:</span><br>
<span class="small">{}</span></div>"#, db::e(c))
            } else { String::new() };
            format!(r#"<div class="banner-{cls} mb-3 rounded">
  <strong><i class="bi bi-exclamation-triangle-fill"></i> Peringatan {level}</strong><br>
  <span class="small">{desc}</span>{catatan}
</div>"#, cls = cls, level = level_text, desc = desc, catatan = catatan_html)
        } else { String::new() };

        let sisa_waktu_row = if sess.status_pengerjaan == "terpental" && sess.sisa_waktu > 0 {
            let m = sess.sisa_waktu / 60;
            let s = sess.sisa_waktu % 60;
            format!(r#"<tr><th class="text-muted small">Sisa Waktu</th>
<td class="text-warning fw-bold">{:02}:{:02}</td></tr>"#, m, s)
        } else { String::new() };

        let aksi_btn = if sess.status_pengerjaan == "selesai" {
            r#"<div class="alert alert-info">Anda telah menyelesaikan ujian ini.</div>
<a href="/peserta/hasil" class="btn btn-primary w-100">Lihat Hasil</a>"#.to_string()
        } else {
            let label = if sess.status_pengerjaan == "terpental" {
                r#"<i class="bi bi-arrow-clockwise"></i> Lanjutkan Ujian"#
            } else {
                r#"<i class="bi bi-play-fill"></i> Mulai Ujian"#
            };
            format!(r#"<div class="d-flex gap-2">
  <a href="/peserta/login" class="btn btn-outline-secondary flex-fill">Kembali</a>
  <a href="/peserta/ujian" class="btn btn-primary flex-fill">{}</a>
</div>"#, label)
        };

        let html = format!(r#"{head}<body class="bg-light">
<div class="container py-5" style="max-width:520px">
  {warning_banner}
  <div class="card border-0 shadow">
    <div class="card-header bg-primary text-white py-3">
      <h5 class="mb-0"><i class="bi bi-clipboard2-check"></i> Konfirmasi Ujian</h5>
    </div>
    <div class="card-body p-4">
      <table class="table table-borderless mb-4">
        <tr><th class="text-muted small" style="width:40%">Nama</th><td class="fw-semibold">{nama}</td></tr>
        <tr><th class="text-muted small">NIM</th><td>{nim}</td></tr>
        <tr><th class="text-muted small">Ujian</th><td class="fw-semibold">{judul}</td></tr>
        <tr><th class="text-muted small">Mata Kuliah</th><td>{mapel}</td></tr>
        <tr><th class="text-muted small">Durasi</th><td>{durasi} menit</td></tr>
        {sisa_waktu_row}
      </table>
      {aksi_btn}
    </div>
  </div>
</div>
</body></html>"#,
            head = base_head("Konfirmasi Ujian"),
            warning_banner = warning_banner,
            nama = db::e(&sess.nama), nim = db::e(&sess.nim),
            judul = db::e(&sess.judul_ujian), mapel = db::e(&sess.mata_kuliah),
            durasi = sess.durasi,
            sisa_waktu_row = sisa_waktu_row,
            aksi_btn = aksi_btn,
        );
        return (jar, Html(html)).into_response();
    }
    Redirect::to("/peserta/login").into_response()
}

// ── Ujian ─────────────────────────────────────────────────────────────────────

async fn ujian(
    State(state): State<AppState>,
    AuthPeserta(mut sess): AuthPeserta,
    jar: PrivateCookieJar<Key>,
) -> impl IntoResponse {
    let p = db::peserta::find(&state.db, sess.id_peserta).await.unwrap_or(None);
    if p.is_none() {
        return Redirect::to("/peserta/login").into_response();
    }
    let mut p = p.unwrap();

    if p.status_pengerjaan == "selesai" {
        return Redirect::to("/peserta/hasil").into_response();
    }

    // Mulai atau lanjutkan
    if p.status_pengerjaan == "belum" {
        db::peserta::mulai(&state.db, p.id_peserta, sess.durasi * 60).await.ok();
        p = db::peserta::find(&state.db, p.id_peserta).await.unwrap_or(None).unwrap_or(p);
    } else if p.status_pengerjaan == "terpental" {
        db::peserta::resume(&state.db, p.id_peserta).await.ok();
        p = db::peserta::find(&state.db, p.id_peserta).await.unwrap_or(None).unwrap_or(p);
    }

    sess.update_from_peserta(&p);
    let jar = set_peserta_cookie(jar, &sess);

    // Load soal
    let soal_list = if sess.acak_soal == 1 {
        db::soal::list_by_paket_shuffled(&state.db, sess.id_paket, sess.id_peserta).await.unwrap_or_default()
    } else {
        db::soal::list_by_paket(&state.db, sess.id_paket).await.unwrap_or_default()
    };

    let jawaban_map = db::peserta::get_jawaban_map(&state.db, p.id_peserta).await.unwrap_or_default();
    let pilihan_map_all = db::soal::list_pilihan_by_paket(&state.db, sess.id_paket).await.unwrap_or_default();

    let mut pil_by_soal: std::collections::HashMap<i64, Vec<&crate::models::soal::SoalPilihan>> = std::collections::HashMap::new();
    for pl in &pilihan_map_all {
        pil_by_soal.entry(pl.id_soal).or_default().push(pl);
    }

    let total = soal_list.len();
    let dijawab_ids: Vec<i64> = jawaban_map.keys().cloned().collect();
    let dijawab_js = serde_json::to_string(&dijawab_ids).unwrap_or_else(|_| "[]".to_string());
    let sisa_waktu = p.sisa_waktu;

    let mut soal_panels = String::new();
    let mut nav_buttons = String::new();

    for (i, s) in soal_list.iter().enumerate() {
        let dijawab = jawaban_map.contains_key(&s.id_soal);
        let dijawab_cls = if dijawab { " dijawab" } else { "" };
        let aktif_cls = if i == 0 { " aktif" } else { "" };
        let d_none = if i > 0 { " d-none" } else { "" };
        let cur_jw = jawaban_map.get(&s.id_soal).map(|s| s.as_str()).unwrap_or("");

        let jenis_label = match s.jenis.as_str() {
            "pg" => "Pilihan Ganda", "bs" => "Benar/Salah", "isian" => "Isian",
            "pgk" => "PG Kompleks", "uraian" => "Uraian", _ => "?",
        };
        let poin_fmt = format!("{:.2}", s.poin).replace('.', ",");

        let pilihan_html = render_soal_pilihan(s, cur_jw, i, &pil_by_soal);

        let prev_btn = if i > 0 {
            format!(r#"<button class="btn btn-outline-secondary btn-prev" data-prev="{}"
  ><i class="bi bi-chevron-left"></i> Sebelumnya</button>"#, i - 1)
        } else {
            r#"<button class="btn btn-outline-secondary" disabled><i class="bi bi-chevron-left"></i> Sebelumnya</button>"#.to_string()
        };
        let next_btn = if i < total - 1 {
            format!(r#"<button class="btn btn-primary btn-next" data-next="{}">Berikutnya <i class="bi bi-chevron-right"></i></button>"#, i + 1)
        } else {
            r#"<button class="btn btn-success" id="btn-submit"><i class="bi bi-check2-all"></i> Kumpulkan Jawaban</button>"#.to_string()
        };

        soal_panels += &format!(r#"<div class="soal-panel card border-0 shadow-sm{d_none}" id="soal-{i}" data-soal-id="{id}">
  <div class="card-body p-4">
    <div class="text-muted small mb-2">
      Soal {n} dari {total}
      <span class="badge text-bg-secondary ms-1">{jenis}</span>
      <span class="badge text-bg-warning ms-1">{poin} poin</span>
    </div>
    <p class="fw-semibold fs-5 mb-4">{teks}</p>
    {gambar}
    {pilihan}
    <div class="d-flex justify-content-between mt-4">
      {prev_btn}
      {next_btn}
    </div>
  </div>
</div>"#,
            d_none = d_none, i = i, id = s.id_soal,
            n = i + 1, total = total,
            jenis = jenis_label, poin = poin_fmt,
            teks = db::e(&s.teks_soal),
            gambar = s.gambar.as_ref().map(|g| format!(r#"<img src="/static/uploads/soal/{}" class="img-fluid rounded mb-3" style="max-height:300px">"#, db::e(g))).unwrap_or_default(),
            pilihan = pilihan_html,
            prev_btn = prev_btn,
            next_btn = next_btn,
        );

        nav_buttons += &format!(r#"<button class="btn-soal{dijawab_cls}{aktif_cls}" data-goto="{i}" id="nav-{i}">{n}</button>"#,
            dijawab_cls = dijawab_cls, aktif_cls = aktif_cls, i = i, n = i + 1);
    }

    let html = format!(r#"{head}<body>
<nav class="navbar navbar-dark bg-dark px-3">
  <span class="navbar-brand small">{judul}</span>
  <span class="text-white small">{nama} · {nim}</span>
  <div id="timer-box" class="text-white px-3 py-1 rounded bg-primary">00:00</div>
</nav>
<div class="container-fluid py-3"><div class="row g-3">
  <div class="col-md-9" id="soal-container">
    {soal_panels}
  </div>
  <div class="col-md-3">
    <div class="card border-0 shadow-sm p-3 sticky-top" style="top:70px">
      <div class="small fw-semibold mb-2 text-muted">Navigasi Soal</div>
      <div class="d-flex flex-wrap gap-1 mb-3" id="nav-soal">{nav_buttons}</div>
      <div class="small text-muted">
        <span class="badge bg-success me-1">&nbsp;</span> Sudah dijawab
        <span class="badge bg-white border ms-2 me-1 text-dark">&nbsp;</span> Belum
      </div>
    </div>
  </div>
</div></div>
<!-- Modal submit -->
<div class="modal fade" id="modal-submit" tabindex="-1">
  <div class="modal-dialog"><div class="modal-content">
    <div class="modal-header"><h5 class="modal-title">Kumpulkan Jawaban?</h5></div>
    <div class="modal-body">
      <p>Pastikan semua soal sudah dijawab sebelum mengumpulkan.</p>
      <p class="text-muted small" id="info-sisa-soal"></p>
      <p class="alert alert-danger d-none mb-0" id="submit-error" role="alert"></p>
    </div>
    <div class="modal-footer">
      <button class="btn btn-secondary" data-bs-dismiss="modal">Kembali</button>
      <button class="btn btn-success" id="btn-konfirmasi-submit">Ya, Kumpulkan</button>
    </div>
  </div></div>
</div>
<script src="/static/vendor/bootstrap.js"></script>
<script>
const SISA_WAKTU = {sisa};
const PESERTA_ID = {pid};
const TOTAL_SOAL = {total};
let sisaDetik = SISA_WAKTU;
let currentSoal = 0;
let dijawab = new Set({dijawab_js});
let sudahSubmit = false;
let violationSent = false;
let timerInterval;
const pendingJawaban = new Set();
const jawabanTerakhir = new Map();
const gagalSimpanJawaban = new Map();
const antreanJawaban = new Map();

const timerEl = document.getElementById('timer-box');
function updateTimer() {{
  const m = String(Math.floor(sisaDetik/60)).padStart(2,'0');
  const s = String(sisaDetik%60).padStart(2,'0');
  timerEl.textContent = m + ':' + s;
  if (sisaDetik <= 300) timerEl.classList.add('warning');
  if (sisaDetik <= 0) {{ clearInterval(timerInterval); submitUjian(); return; }}
  sisaDetik--;
}}
timerInterval = setInterval(updateTimer, 1000);
updateTimer();

function tampilSoal(n) {{
  document.querySelectorAll('.soal-panel').forEach(el => el.classList.add('d-none'));
  document.getElementById('soal-' + n)?.classList.remove('d-none');
  document.querySelectorAll('.btn-soal').forEach(el => el.classList.remove('aktif'));
  document.getElementById('nav-' + n)?.classList.add('aktif');
  currentSoal = n;
}}
document.querySelectorAll('[data-next]').forEach(b => b.addEventListener('click', () => tampilSoal(+b.dataset.next)));
document.querySelectorAll('[data-prev]').forEach(b => b.addEventListener('click', () => tampilSoal(+b.dataset.prev)));
document.querySelectorAll('[data-goto]').forEach(b => b.addEventListener('click', () => tampilSoal(+b.dataset.goto)));

function kirimJawaban(id_soal, jawaban, nomor) {{
  const sudahDijawab = jawaban.length > 0;
  if (sudahDijawab) dijawab.add(+id_soal);
  else dijawab.delete(+id_soal);
  document.getElementById('nav-' + nomor)?.classList.toggle('dijawab', sudahDijawab);
  const data = {{
    id_soal:String(id_soal),
    jawaban,
    peserta_id:String(PESERTA_ID)
  }};
  jawabanTerakhir.set(data.id_soal, data);
  return simpanJawaban(data);
}}

function simpanJawaban(data) {{
  const id_soal = data.id_soal;
  const previous = antreanJawaban.get(id_soal) || Promise.resolve();
  const request = previous.catch(() => {{}}).then(() => fetch('/api/jawab', {{
      method:'POST',
      body:new URLSearchParams(data)
    }})).then(async response => {{
      const result = await response.json();
      if (!response.ok || result.error) throw new Error(result.error || `HTTP ${{response.status}}`);
    }});
  antreanJawaban.set(id_soal, request);
  pendingJawaban.add(request);
  request.then(
    () => {{
      pendingJawaban.delete(request);
      if (antreanJawaban.get(id_soal) === request) antreanJawaban.delete(id_soal);
      if (gagalSimpanJawaban.get(data.id_soal)?.jawaban === data.jawaban) {{
        gagalSimpanJawaban.delete(data.id_soal);
      }}
    }},
    error => {{
      pendingJawaban.delete(request);
      if (antreanJawaban.get(id_soal) === request) antreanJawaban.delete(id_soal);
      if (jawabanTerakhir.get(data.id_soal)?.jawaban === data.jawaban) {{
        gagalSimpanJawaban.set(data.id_soal, data);
      }}
      console.error('Gagal menyimpan jawaban:', error);
    }}
  );
  return request;
}}

document.querySelectorAll('.opsi-radio').forEach(r => {{
  r.addEventListener('change', function() {{
    document.querySelectorAll(`[name="opsi_${{this.dataset.soalId}}"]`).forEach(x => {{
      x.closest('.form-check').classList.toggle('border-primary', x.checked);
      x.closest('.form-check').classList.toggle('bg-light', x.checked);
    }});
    kirimJawaban(this.dataset.soalId, this.value, +this.dataset.nomor);
  }});
}});

document.querySelectorAll('.opsi-check').forEach(cb => {{
  cb.addEventListener('change', function() {{
    const soalId = this.dataset.soalId;
    const nomor = +this.dataset.nomor;
    const dipilih = Array.from(document.querySelectorAll(`input[name="pgk_${{soalId}}[]"]:checked`)).map(x => x.value);
    document.querySelectorAll(`input[name="pgk_${{soalId}}[]"]`).forEach(x => {{
      x.closest('.form-check').classList.toggle('border-primary', x.checked);
      x.closest('.form-check').classList.toggle('bg-light', x.checked);
    }});
    kirimJawaban(soalId, dipilih.join(','), nomor);
  }});
}});

document.querySelectorAll('.jawaban-isian, .jawaban-uraian').forEach(inp => {{
  inp.addEventListener('blur', function() {{
    if (this.value.trim()) kirimJawaban(this.dataset.soalId, this.value.trim(), +this.dataset.nomor);
  }});
}});

document.getElementById('btn-submit')?.addEventListener('click', function() {{
  const belum = TOTAL_SOAL - dijawab.size;
  document.getElementById('info-sisa-soal').textContent =
    belum > 0 ? `Masih ada ${{belum}} soal yang belum dijawab.` : 'Semua soal sudah dijawab.';
  new bootstrap.Modal(document.getElementById('modal-submit')).show();
}});

const submitButton = document.getElementById('btn-konfirmasi-submit');
const submitError = document.getElementById('submit-error');
submitButton?.addEventListener('click', submitUjian);

async function submitUjian() {{
  if (sudahSubmit) return;
  sudahSubmit = true;
  clearInterval(timerInterval);
  if (submitButton) submitButton.disabled = true;
  submitError.classList.add('d-none');
  try {{
    await Promise.all([...pendingJawaban].map(request => request.catch(() => {{}})));
    await Promise.all([...gagalSimpanJawaban.values()].map(simpanJawaban));
    const response = await fetch('/api/submit', {{
      method:'POST',
      body:new URLSearchParams({{peserta_id:String(PESERTA_ID)}})
    }});
    const result = await response.json();
    if (!response.ok || result.error) throw new Error(result.error || `HTTP ${{response.status}}`);
    window.location.href = '/peserta/hasil';
  }} catch (error) {{
    console.error('Gagal mengumpulkan ujian:', error);
    sudahSubmit = false;
    if (submitButton) submitButton.disabled = false;
    submitError.textContent = 'Gagal mengirim ujian. Periksa koneksi lalu coba kumpulkan kembali.';
    submitError.classList.remove('d-none');
    bootstrap.Modal.getOrCreateInstance(document.getElementById('modal-submit')).show();
    if (sisaDetik > 0) timerInterval = setInterval(updateTimer, 1000);
  }}
}}

function kirimPelanggaran(jenis) {{
  if (sudahSubmit || violationSent) return;
  violationSent = true;
  const data = `peserta_id=${{PESERTA_ID}}&jenis=${{jenis}}`;
  if (navigator.sendBeacon) {{
    navigator.sendBeacon('/api/pelanggaran', new Blob([data], {{type:'application/x-www-form-urlencoded'}}));
  }} else {{
    fetch('/api/pelanggaran', {{method:'POST',body:new URLSearchParams({{peserta_id:String(PESERTA_ID),jenis}})}});
  }}
  setTimeout(() => window.location.href = '/peserta/login', 300);
}}

document.addEventListener('visibilitychange', () => {{ if (document.hidden) kirimPelanggaran('pindah_tab'); }});
window.addEventListener('beforeunload', () => {{ kirimPelanggaran('tutup_app'); }});
</script>
</body></html>"#,
        head = base_head("Ujian"),
        judul = db::e(&sess.judul_ujian),
        nama = db::e(&sess.nama), nim = db::e(&sess.nim),
        soal_panels = soal_panels,
        nav_buttons = nav_buttons,
        sisa = sisa_waktu, pid = p.id_peserta,
        total = total, dijawab_js = dijawab_js,
    );

    (jar, Html(html)).into_response()
}

fn render_soal_pilihan(
    s: &crate::models::soal::Soal,
    cur_jw: &str,
    nomor: usize,
    pil_by_soal: &std::collections::HashMap<i64, Vec<&crate::models::soal::SoalPilihan>>,
) -> String {
    match s.jenis.as_str() {
        "isian" => format!(r#"<input type="text" class="form-control form-control-lg jawaban-isian"
  data-soal-id="{id}" data-nomor="{n}"
  placeholder="Tulis jawaban Anda di sini..." value="{val}">
<div class="form-text">Jawaban isian dinilai setelah ujian selesai.</div>"#,
            id = s.id_soal, n = nomor, val = db::e(cur_jw)),

        "uraian" => format!(r#"<textarea class="form-control jawaban-uraian" rows="6"
  data-soal-id="{id}" data-nomor="{n}"
  placeholder="Tulis uraian jawaban Anda di sini...">{val}</textarea>
<div class="form-text">Jawaban uraian dinilai setelah ujian selesai.</div>"#,
            id = s.id_soal, n = nomor, val = db::e(cur_jw)),

        "pg" | "pgk" => {
            let terpilih: Vec<&str> = cur_jw.split(',').filter(|s| !s.is_empty()).collect();
            let kompleks = s.jenis == "pgk";
            let input_type = if kompleks { "checkbox" } else { "radio" };
            let input_class = if kompleks { "opsi-check" } else { "opsi-radio" };
            let name = if kompleks { format!("pgk_{}[]", s.id_soal) } else { format!("opsi_{}", s.id_soal) };
            let mut html = String::new();
            let empty_vec = vec![];
            let opsi = pil_by_soal.get(&s.id_soal).unwrap_or(&empty_vec);
            for option in opsi {
                let huruf = crate::models::soal::label_pilihan(
                    option.urutan_benar.saturating_sub(1).max(0) as usize,
                );
                let dipilih = if kompleks {
                    terpilih.contains(&huruf.as_str())
                } else {
                    cur_jw.eq_ignore_ascii_case(&huruf)
                };
                let checked = if dipilih { " checked" } else { "" };
                let hi = if !checked.is_empty() { " border-primary bg-light" } else { "" };
                html += &format!(r#"<div class="form-check mb-2 p-3 border rounded{hi}">
  <input class="form-check-input {input_class}" type="{input_type}" name="{name}"
    id="opt_{id}_{opt}" value="{huruf}" data-soal-id="{id}" data-nomor="{n}"{checked}>
  <label class="form-check-label w-100" for="opt_{id}_{opt}">
    <span class="fw-bold">{huruf}.</span> {val}
  </label>
</div>"#, hi=hi, id=s.id_soal, opt=option.id_pilihan, huruf=huruf,
   val=db::e(&option.teks), n=nomor, checked=checked,
   input_class=input_class, input_type=input_type, name=name);
            }
            if kompleks {
                html += r#"<div class="form-text">Pilih semua jawaban yang benar (bisa lebih dari satu).</div>"#;
            }
            html
        }

        "bs" => {
            let mut html = String::new();
            for (k, label) in &[("B","Benar"),("S","Salah")] {
                let checked = if cur_jw == *k { " checked" } else { "" };
                let hi = if !checked.is_empty() { " border-primary bg-light" } else { "" };
                html += &format!(r#"<div class="form-check mb-2 p-3 border rounded{hi}">
  <input class="form-check-input opsi-radio" type="radio" name="opsi_{id}"
    id="opt_{id}_{k}" value="{k}" data-soal-id="{id}" data-nomor="{n}"{checked}>
  <label class="form-check-label w-100" for="opt_{id}_{k}">
    <span class="fw-bold">{icon}.</span> {label}
  </label>
</div>"#, hi=hi, id=s.id_soal, k=k,
   icon=if *k == "B" {"✓"} else {"✗"}, label=label, n=nomor, checked=checked);
            }
            html
        }

        _ => String::new(),
    }
}

#[cfg(test)]
mod render_question_tests {
    use super::*;
    use crate::models::soal::{Soal, SoalPilihan};

    #[test]
    fn participant_only_sees_options_saved_for_the_question() {
        let soal = Soal {
            id_soal: 7,
            id_paket: 1,
            jenis: "pg".to_string(),
            teks_soal: "Question".to_string(),
            gambar: None,
            opsi_a: None,
            opsi_b: None,
            opsi_c: None,
            opsi_d: None,
            opsi_e: None,
            kunci_jawaban: Some("B".to_string()),
            kunci_teks: None,
            poin: 1.0,
            urutan: 0,
        };
        let options = vec![
            SoalPilihan { id_pilihan: 1, id_soal: 7, teks: "Option one".to_string(), urutan_benar: 1 },
            SoalPilihan { id_pilihan: 2, id_soal: 7, teks: "Option two".to_string(), urutan_benar: 2 },
        ];
        let options_by_question = std::collections::HashMap::from([
            (7, options.iter().collect::<Vec<_>>()),
        ]);

        let html = render_soal_pilihan(&soal, "B", 0, &options_by_question);

        assert!(html.contains("Option one"));
        assert!(html.contains("Option two"));
        assert!(!html.contains("value=\"C\""));
        assert_eq!(html.matches("type=\"radio\"").count(), 2);
    }
}

// ── Hasil ─────────────────────────────────────────────────────────────────────

async fn hasil(
    State(state): State<AppState>,
    AuthPeserta(sess): AuthPeserta,
) -> impl IntoResponse {
    let hasil = db::hasil::find_by_peserta(&state.db, sess.id_peserta).await.unwrap_or(None);
    if hasil.is_none() {
        return Redirect::to("/peserta/ujian").into_response();
    }
    let hasil = hasil.unwrap();

    let icon = if hasil.nilai >= 60.0 {
        r#"<i class="bi bi-patch-check-fill text-success"></i>"#
    } else {
        r#"<i class="bi bi-patch-exclamation-fill text-warning"></i>"#
    };

    let menunggu_badge = if hasil.menunggu_penilaian > 0 {
        r#"<span class="badge text-bg-warning ms-2">Sementara — menunggu penilaian isian</span>"#
    } else { "" };

    let durasi_str = db::format_durasi(hasil.durasi_pengerjaan);
    let status_cap = {
        let s = &hasil.status_akhir;
        let mut c = s.chars();
        c.next().map(|x| x.to_uppercase().to_string() + c.as_str()).unwrap_or_default()
    };

    let html = format!(r#"{head}<body class="bg-light">
<div class="container py-5" style="max-width:720px">
  <div class="card border-0 shadow mb-4">
    <div class="card-body p-5 text-center">
      <div class="fs-1 mb-3">{icon}</div>
      <h3 class="fw-bold">{nama}</h3>
      <div class="text-muted mb-3">{nim} · {judul}</div>
      <div class="display-4 fw-bold text-primary mb-1">{nilai:.2}</div>
      <div class="text-muted mb-4">Nilai Akhir {menunggu}</div>
      <div class="row g-3 justify-content-center">
        <div class="col-auto"><div class="border rounded p-3 text-center" style="min-width:120px">
          <div class="fs-4 fw-bold text-success">{benar}</div>
          <div class="small text-muted">Benar dari {total}</div>
        </div></div>
        <div class="col-auto"><div class="border rounded p-3 text-center" style="min-width:120px">
          <div class="fs-4 fw-bold text-primary">{poin_d:.2}</div>
          <div class="small text-muted">Poin dari {poin_t:.2}</div>
        </div></div>
        <div class="col-auto"><div class="border rounded p-3 text-center" style="min-width:120px">
          <div class="fs-4 fw-bold text-secondary">{durasi}</div>
          <div class="small text-muted">Waktu Pengerjaan</div>
        </div></div>
        <div class="col-auto"><div class="border rounded p-3 text-center" style="min-width:120px">
          <div class="fs-4 fw-bold">
            <span class="badge badge-{status_raw} fs-6">{status}</span>
          </div>
          <div class="small text-muted">Status</div>
        </div></div>
      </div>
    </div>
  </div>
  <div class="text-center mt-4">
    <a href="/peserta/logout" class="btn btn-outline-secondary">Selesai</a>
  </div>
</div>
</body></html>"#,
        head = base_head("Hasil Ujian"),
        icon = icon,
        nama = db::e(&sess.nama), nim = db::e(&sess.nim), judul = db::e(&sess.judul_ujian),
        nilai = hasil.nilai,
        menunggu = menunggu_badge,
        benar = hasil.jumlah_benar, total = hasil.total_soal,
        poin_d = hasil.poin_diperoleh, poin_t = hasil.total_poin,
        durasi = durasi_str,
        status_raw = hasil.status_akhir,
        status = status_cap,
    );

    Html(html).into_response()
}
