use axum::{
    extract::FromRequestParts,
    http::{request::Parts, StatusCode},
    response::{IntoResponse, Redirect, Response},
};
use axum_extra::extract::cookie::{Key, PrivateCookieJar};
use async_trait::async_trait;
use crate::middleware::session::{get_pengawas_session, get_peserta_session, SessionPengawas, SessionPeserta};

/// Extractor for authenticated pengawas - redirects to login if not authenticated
pub struct AuthPengawas(pub SessionPengawas);

/// Extractor for authenticated peserta - redirects to login if not authenticated  
pub struct AuthPeserta(pub SessionPeserta);

#[async_trait]
impl<S> FromRequestParts<S> for AuthPengawas
where
    S: Send + Sync,
    Key: axum::extract::FromRef<S>,
{
    type Rejection = Response;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        let jar = PrivateCookieJar::<Key>::from_request_parts(parts, state)
            .await
            .map_err(|_| Redirect::to("/pengawas/login").into_response())?;
        match get_pengawas_session(&jar) {
            Some(sess) => Ok(AuthPengawas(sess)),
            None => Err(Redirect::to("/pengawas/login").into_response()),
        }
    }
}

#[async_trait]
impl<S> FromRequestParts<S> for AuthPeserta
where
    S: Send + Sync,
    Key: axum::extract::FromRef<S>,
{
    type Rejection = Response;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        let jar = PrivateCookieJar::<Key>::from_request_parts(parts, state)
            .await
            .map_err(|_| Redirect::to("/peserta/login").into_response())?;
        match get_peserta_session(&jar) {
            Some(sess) => Ok(AuthPeserta(sess)),
            None => Err(Redirect::to("/peserta/login").into_response()),
        }
    }
}

#[allow(dead_code)]
pub fn html_error(msg: &str, status: StatusCode) -> Response {
    (status, axum::response::Html(format!(
        r#"<!DOCTYPE html><html><head><meta charset="UTF-8"><title>Error</title></head>
<body style="font-family:sans-serif;max-width:500px;margin:4rem auto;text-align:center">
<h2 style="color:#dc3545">Error {}</h2><p>{}</p><a href="/">Kembali</a></body></html>"#,
        status.as_u16(), msg
    ))).into_response()
}
