use laravel::auth::Authenticated;
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::epoch::{self, EntitlementChanged};
use crate::users::User;

pub async fn status(_user: Authenticated<User>) -> Json<Value> {
    Json(json!({ "epoch": epoch::current() }))
}

pub async fn reconnect(user: Authenticated<User>) -> Json<Value> {
    Json(json!({ "epoch": epoch::current(), "token": epoch::sign(user.id, epoch::current()) }))
}

/// The epoch moves whether or not the push gets through, as it would if Reverb were down.
pub async fn bump(_user: Authenticated<User>) -> Response {
    let epoch = epoch::bump();

    let push = (EntitlementChanged { tenant: 1, epoch }).dispatch().await;

    if let Err(error) = &push {
        println!("[s340] push lost at epoch {epoch}: {error}");
    }

    Json(json!({ "epoch": epoch, "pushed": push.is_ok() })).into_response()
}
