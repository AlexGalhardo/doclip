//! Signed-in endpoints of the error report card, the "Report" prompt and browser errors.
//! Nothing here ever returns the saved token.

use laravel::axum::Json as AxumJson;
use laravel::http::{IntoResponse, Json, Response, StatusCode};
use laravel::session::Session;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::http::guard::current_session;
use crate::telemetry::{self, Reporter, TokenError};

const MAX_BROWSER_MESSAGE_CHARS: usize = 4_000;

/// No `Debug`: it may hold the token.
#[derive(Deserialize)]
pub struct TokenPayload {
    #[serde(default)]
    token: String,
}

#[derive(Deserialize)]
pub struct BrowserError {
    message: String,
}

fn reply(status: StatusCode, body: Value) -> Response {
    Json(body).into_response().with_status(status)
}

async fn reporter(session: &Session) -> Result<&'static Reporter, StatusCode> {
    // A session that cannot be checked is not let in.
    if !matches!(current_session(session).await, Ok(Some(_))) {
        return Err(StatusCode::UNAUTHORIZED);
    }
    telemetry::installed().ok_or(StatusCode::SERVICE_UNAVAILABLE)
}

fn refuse(status: StatusCode) -> Response {
    reply(status, json!({ "error": "report.token_storage" }))
}

fn token_reply(result: Result<(), TokenError>) -> Response {
    match result {
        Ok(()) => reply(StatusCode::OK, json!({ "ok": true })),
        Err(err) => reply(
            StatusCode::UNPROCESSABLE_ENTITY,
            json!({ "error": err.label_key() }),
        ),
    }
}

/// Whether a token is saved, and the latest errors.
pub async fn status(session: Session) -> Response {
    match reporter(&session).await {
        Ok(reporter) => reply(
            StatusCode::OK,
            json!({ "has_token": reporter.has_token(), "recent": reporter.recent() }),
        ),
        Err(status) => refuse(status),
    }
}

pub async fn save_token(session: Session, AxumJson(payload): AxumJson<TokenPayload>) -> Response {
    match reporter(&session).await {
        Ok(reporter) => token_reply(reporter.save_token(&payload.token)),
        Err(status) => refuse(status),
    }
}

pub async fn remove_token(session: Session) -> Response {
    match reporter(&session).await {
        Ok(reporter) => token_reply(reporter.remove_token()),
        Err(status) => refuse(status),
    }
}

/// Tests the typed token, or the saved one when none is typed.
pub async fn test_token(session: Session, AxumJson(payload): AxumJson<TokenPayload>) -> Response {
    let reporter = match reporter(&session).await {
        Ok(reporter) => reporter,
        Err(status) => return refuse(status),
    };
    let result = tokio::task::spawn_blocking(move || reporter.test_token(&payload.token))
        .await
        .unwrap_or(Err(TokenError::Rejected));
    token_reply(result)
}

/// Hands over, once, the error the user should be offered to report.
pub async fn take_prompt(session: Session) -> Response {
    match reporter(&session).await {
        Ok(reporter) => reply(StatusCode::OK, json!({ "report": reporter.take_prompt() })),
        Err(status) => refuse(status),
    }
}

pub async fn browser_error(
    session: Session,
    AxumJson(payload): AxumJson<BrowserError>,
) -> Response {
    match reporter(&session).await {
        Ok(_) => {
            let message: String = payload
                .message
                .chars()
                .take(MAX_BROWSER_MESSAGE_CHARS)
                .collect();
            telemetry::capture("frontend", &message, |report| report);
            reply(StatusCode::ACCEPTED, json!({ "ok": true }))
        }
        Err(status) => refuse(status),
    }
}
