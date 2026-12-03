use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::prelude::*;

use crate::http::handlers;

pub fn routes(route: &mut Router) {
    route.get("/", handlers::root);
    route.get("/login", handlers::show_login).middleware(RedirectIfAuthenticated);
    route.post("/login", handlers::login);
    route.post("/logout", handlers::logout);

    route.get("/platform", handlers::home).middleware(Authenticate);
    route.get("/whoami", handlers::whoami);
}
