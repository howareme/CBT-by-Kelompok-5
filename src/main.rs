mod db;
mod ai;
mod logic;
mod middleware;
mod models;
mod routes;

use anyhow::Result;
use axum::{extract::FromRef, Router};
use axum_extra::extract::cookie::Key;
use std::{path::PathBuf, process::Stdio};
use tokio_rusqlite::Connection;
use tower_http::services::ServeDir;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

/// Application state shared across all handlers
#[derive(Clone)]
pub struct AppState {
    pub db: Connection,
    pub key: Key,
}

/// Required for PrivateCookieJar extraction from state
impl FromRef<AppState> for Key {
    fn from_ref(state: &AppState) -> Self {
        state.key.clone()
    }
}

fn db_path() -> PathBuf {
    if cfg!(debug_assertions) {
        std::env::current_dir()
            .unwrap_or_else(|_| PathBuf::from("."))
            .join("data")
            .join("cbt.db")
    } else {
        std::env::var_os("CBT_DATA_DIR")
            .map(PathBuf::from)
            .or_else(|| {
                std::env::var_os("LOCALAPPDATA")
                    .map(|path| PathBuf::from(path).join("CBT").join("data"))
            })
            .unwrap_or_else(|| {
                std::env::current_exe()
                    .unwrap_or_else(|_| PathBuf::from("cbt"))
                    .parent()
                    .unwrap_or_else(|| std::path::Path::new("."))
                    .to_path_buf()
                    .join("data")
            })
            .join("cbt.db")
    }
}

fn static_dir() -> PathBuf {
    if cfg!(debug_assertions) {
        std::env::current_dir()
            .unwrap_or_else(|_| PathBuf::from("."))
            .join("static")
    } else {
        std::env::current_exe()
            .unwrap_or_else(|_| PathBuf::from("cbt"))
            .parent()
            .unwrap_or_else(|| std::path::Path::new("."))
            .to_path_buf()
            .join("static")
    }
}

async fn start_bundled_ollama() -> Result<Option<tokio::process::Child>> {
    if std::env::var_os("CBT_AI_OLLAMA_URL").is_some() {
        return Ok(None);
    }

    let app_dir = std::env::current_exe()?
        .parent()
        .ok_or_else(|| anyhow::anyhow!("direktori aplikasi tidak ditemukan"))?
        .to_path_buf();
    let ollama_dir = app_dir.join("ollama");
    let executable = ollama_dir.join("ollama.exe");
    if !executable.is_file() {
        return Ok(None);
    }

    let listener = std::net::TcpListener::bind("127.0.0.1:0")?;
    let port = listener.local_addr()?.port();
    drop(listener);
    std::env::set_var(
        "CBT_AI_OLLAMA_URL",
        format!("http://127.0.0.1:{port}"),
    );

    let mut command = tokio::process::Command::new(executable);
    command
        .arg("serve")
        .current_dir(&ollama_dir)
        .env("OLLAMA_HOST", format!("127.0.0.1:{port}"))
        .env("OLLAMA_MODELS", ollama_dir.join("models"))
        .env("OLLAMA_NO_CLOUD", "1")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .kill_on_drop(true);
    #[cfg(target_os = "windows")]
    {
        command.creation_flags(0x08000000);
    }
    Ok(Some(command.spawn()?))
}

#[tokio::main]
async fn main() -> Result<()> {
    // Init tracing
    tracing_subscriber::registry()
        .with(tracing_subscriber::EnvFilter::try_from_default_env()
            .unwrap_or_else(|_| "cbt=info,tower_http=debug".into()))
        .with(tracing_subscriber::fmt::layer())
        .init();

    // Ensure data directory exists
    let db_file = db_path();
    if let Some(parent) = db_file.parent() {
        std::fs::create_dir_all(parent)?;
    }
    tracing::info!("Database: {}", db_file.display());

    // Open SQLite
    let conn = Connection::open(&db_file).await?;

    // Run migrations
    db::run_migrations(&conn).await?;
    tracing::info!("Migrations complete");

    // Also set the default admin password to bcrypt hash of "admin123"
    // The SQL seed uses a placeholder hash — fix it on first run
    fix_admin_password(&conn).await;

    let key = middleware::session::cookie_key();
    let state = AppState { db: conn, key };

    let ollama_process = match start_bundled_ollama().await {
        Ok(process) => process,
        Err(e) => {
            tracing::error!("gagal memulai Ollama bundled; CBT tetap berjalan: {}", e);
            None
        }
    };
    let bundled_ollama_started = ollama_process.is_some();
    let ai_db = state.db.clone();
    tokio::spawn(async move {
        if bundled_ollama_started {
            if let Err(e) = ai::wait_until_available().await {
                tracing::error!("Ollama bundled tidak siap: {}", e);
                return;
            }
        }
        if let Err(e) = ai::process_pending(&ai_db).await {
            tracing::error!("gagal memproses antrean penilaian AI saat startup: {}", e);
        }
    });

    // Static files
    let static_path = static_dir();
    tracing::info!("Static files: {}", static_path.display());

    let app = Router::new()
        .merge(routes::setup::router())
        .merge(routes::pengawas::router())
        .merge(routes::pengawas::router_import())
        .merge(routes::sesi::router())
        .merge(routes::peserta::router())
        .merge(routes::api::router())
        .nest_service("/static", ServeDir::new(&static_path))
        .with_state(state);

    let addr = "0.0.0.0:8080";
    tracing::info!("Listening on http://{}", addr);

    // Open browser after short delay
    tokio::spawn(async {
        tokio::time::sleep(tokio::time::Duration::from_millis(1000)).await;
        if let Err(e) = webbrowser::open("http://localhost:8080") {
            tracing::warn!("Could not open browser: {}", e);
        }
    });

    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;

    drop(ollama_process);
    Ok(())
}

/// On first run the seed SQL inserts a placeholder hash — replace with real bcrypt hash
async fn fix_admin_password(db: &Connection) {
    // Seed SQL inserts a known placeholder hash — detect it by checking
    // if it matches the specific placeholder string in migrations/001_init.sql
    const PLACEHOLDER: &str = "$2b$12$LQv3c1yqBwEHPg39i3YaOuGHt3G4j9L8K2m5N7p0R1s4T6v8X9zA2";

    let needs_fix: bool = db.call(|conn| {
        let result: rusqlite::Result<String> = conn.query_row(
            "SELECT password FROM pengawas WHERE username='admin' LIMIT 1",
            [],
            |r| r.get(0),
        );
        Ok(matches!(result, Ok(ref h) if h == PLACEHOLDER))
    }).await.unwrap_or(false);

    if needs_fix {
        if let Ok(hash) = bcrypt::hash("admin123", 10) {
            db.call(move |conn| {
                conn.execute(
                    "UPDATE pengawas SET password=?1 WHERE username='admin'",
                    rusqlite::params![hash],
                )?;
                Ok(())
            }).await.ok();
            tracing::info!("Admin password initialized → username: admin, password: admin123");
        }
    }
}
