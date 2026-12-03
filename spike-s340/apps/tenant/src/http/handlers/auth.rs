use laravel::auth::Auth;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::users::{User, member};

#[laravel::auth::page(login)]
pub async fn show_login() -> Page {
    inertia::render("Login", props! {})
}

/// The bare domain: the editor for a signed-in Member, the login page for everyone else.
pub async fn root(auth: Auth<User>) -> laravel::Result<Redirect> {
    let target = if auth.check().await? { "/app" } else { "/login" };

    Ok(Redirect::to(target))
}

pub async fn login(auth: Auth<User>) -> laravel::Result<Redirect> {
    auth.login(&member()).await?;

    Ok(Redirect::to("/app"))
}

pub async fn logout(auth: Auth<User>) -> laravel::Result<Redirect> {
    auth.logout().await?;

    Ok(Redirect::to("/login"))
}
