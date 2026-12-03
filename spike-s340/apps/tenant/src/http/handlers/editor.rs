use laravel::auth::Authenticated;
use laravel::inertia::{self, props};
use laravel::prelude::*;
use serde_json::json;

use crate::epoch::{self, current};
use crate::users::User;

// Header names are case-insensitive on the wire and arrive lower-cased.
pub const TOKEN_HEADER: &str = "x-saasamples-epoch";

#[laravel::input]
pub struct Submit {
    pub note: String,
}

// `Request` reads the body, so it must be the last argument.
pub async fn show(user: Authenticated<User>, request: Request) -> Response {
    if let Some(response) = drift(&request) {
        return response;
    }

    inertia::render(
        "Editor",
        props! {
            epoch => current(),
            token => epoch::sign(user.id, current()),
            email => user.email.clone(),
            csrf => request.session().ok().map(|session| session.token()),
        },
    )
    .into_response()
}

pub async fn submit(user: Authenticated<User>, request: Request) -> laravel::Result<Response> {
    if let Some(response) = drift(&request) {
        return Ok(response);
    }

    let form: Submit = request.parse()?;
    println!("[s340] user {} saved {:?} at epoch {}", user.id, form.note, current());

    Ok(Redirect::to("/app").with("saved", form.note).into_response())
}

/// `Some` only when a token is present and was signed at another epoch. A missing token is a first visit.
fn drift(request: &Request) -> Option<Response> {
    let token = request.header(TOKEN_HEADER)?;
    let (_, token_epoch) = epoch::verify(token)?;

    (token_epoch != current()).then(|| conflict(token_epoch))
}

/// A JSON body with no `X-Inertia` header and no `X-Inertia-Location`, so the client keeps the page mounted.
fn conflict(token_epoch: u64) -> Response {
    Json(json!({ "reason": "epoch_drift", "token_epoch": token_epoch, "live_epoch": current() }))
        .with_status(409)
        .into_response()
}
