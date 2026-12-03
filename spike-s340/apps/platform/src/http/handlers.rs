use laravel::auth::{Auth, Authenticated};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::users::{User, operator};

#[laravel::auth::page(login)]
pub async fn show_login() -> Page {
    inertia::render("Login", props! {})
}

/// The bare domain: the console for a signed-in Operator, the login page for everyone else.
pub async fn root(auth: Auth<User>) -> laravel::Result<Redirect> {
    let target = if auth.check().await? { "/platform" } else { "/login" };

    Ok(Redirect::to(target))
}

pub async fn login(auth: Auth<User>) -> laravel::Result<Redirect> {
    auth.login(&operator()).await?;

    Ok(Redirect::to("/platform"))
}

pub async fn logout(auth: Auth<User>) -> laravel::Result<Redirect> {
    auth.logout().await?;

    Ok(Redirect::to("/login"))
}

pub async fn home(_user: Authenticated<User>) -> Page {
    inertia::render("Home", props! { name => laravel::config().app.name.clone() })
}

/// A plain answer, so `curl` can ask who the session belongs to.
pub async fn whoami(user: Authenticated<User>) -> String {
    format!("{} on {}", user.email, laravel::config().app.name)
}
