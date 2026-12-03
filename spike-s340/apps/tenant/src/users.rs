use laravel::auth::{Authenticatable, UserProvider};
use laravel::hash::PasswordHash;

/// The one Member the spike knows. No model and no database stand behind it.
#[derive(Clone)]
pub struct User {
    pub id: u64,
    pub email: String,
}

impl Authenticatable for User {
    type Id = u64;

    fn auth_id(&self) -> u64 {
        self.id
    }

    fn auth_password(&self) -> Option<&PasswordHash> {
        None
    }

    fn remember_token(&self) -> Option<&str> {
        None
    }
}

pub const MEMBER_EMAIL: &str = "member@spike.test";

pub fn member() -> User {
    User { id: 1, email: MEMBER_EMAIL.to_owned() }
}

pub struct Users;

impl UserProvider for Users {
    type User = User;

    async fn find(&self, id: &u64) -> laravel::Result<Option<User>> {
        Ok((*id == 1).then(member))
    }

    async fn find_for_login(&self, email: &str) -> laravel::Result<Option<User>> {
        Ok((email == MEMBER_EMAIL).then(member))
    }

    async fn update_password(&self, _: &User, _: &PasswordHash) -> laravel::Result<()> {
        Ok(())
    }

    async fn update_remember_token(&self, _: &User, _: &str) -> laravel::Result<()> {
        Ok(())
    }
}
