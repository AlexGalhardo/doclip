//! Who may reach a route. `TrustHosts` only filters the `Host` header, which any client can forge,
//! so access is decided by the session and, where that is not enough, by the peer's address.

use laravel::http::{IntoResponse, Json, Middleware, Next, Request, Response, StatusCode};
use laravel::session::Session;
use serde_json::json;

use crate::auth;
use crate::domain::AuthSession;
use crate::store;

/// The signed-in user, or the implicit one in a build with authentication disabled. A session
/// opened before the last password change of its account counts as signed out.
///
/// # Errors
/// Returns any database failure while checking the session counter.
pub async fn current_session(session: &Session) -> laravel::Result<Option<AuthSession>> {
    if !auth::enabled() {
        return Ok(Some(AuthSession::direct_access()));
    }
    let Some(user) = session.get::<AuthSession>("auth_user") else {
        return Ok(None);
    };
    Ok(store::is_session_current(&user).await?.then_some(user))
}

fn refuse(status: StatusCode, message: &str) -> Response {
    Json(json!({ "error": message }))
        .into_response()
        .with_status(status)
}

/// Answers `401` to requests without a current signed-in session.
#[derive(Debug, Clone, Copy)]
pub struct RequireSession;

impl Middleware for RequireSession {
    async fn handle(&self, request: Request, next: Next) -> laravel::Result<Response> {
        if !auth::enabled() {
            return Ok(next.run(request).await);
        }
        let current = match request.session() {
            Ok(session) => current_session(session).await?,
            Err(_) => None,
        };
        if current.is_none() {
            return Ok(refuse(StatusCode::UNAUTHORIZED, "Authentication required."));
        }
        Ok(next.run(request).await)
    }
}

/// Answers `403` to requests that do not come from the computer running the server.
#[derive(Debug, Clone, Copy)]
pub struct LocalOnly;

impl Middleware for LocalOnly {
    async fn handle(&self, request: Request, next: Next) -> laravel::Result<Response> {
        if !request.ip().is_loopback() {
            return Ok(refuse(
                StatusCode::FORBIDDEN,
                "This is only allowed on the computer running DoClip.",
            ));
        }
        Ok(next.run(request).await)
    }
}
