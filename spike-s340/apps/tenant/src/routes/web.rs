use laravel::auth::{Authenticate, Authenticated, RedirectIfAuthenticated};
use laravel::prelude::*;
use serde_json::json;

use crate::http::handlers::{auth, editor, epoch};
use crate::users::User;

pub fn routes(route: &mut Router) {
    route.get("/", auth::root);
    route.get("/login", auth::show_login).middleware(RedirectIfAuthenticated);
    route.post("/login", auth::login);
    route.post("/logout", auth::logout);

    route.get("/app", editor::show).middleware(Authenticate);
    route.post("/app/submit", editor::submit).middleware(Authenticate);

    route.get("/epoch/status", epoch::status).middleware(Authenticate);
    route.post("/epoch/reconnect", epoch::reconnect).middleware(Authenticate);
    route.post("/epoch/bump", epoch::bump).middleware(Authenticate);

    route.get("/whoami", |user: Authenticated<User>| async move { user.email.clone() });

    route.get("/health", async || Json(json!({ "status": "ok" })));
    route.fallback(async || laravel::abort(404));
}
