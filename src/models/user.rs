use laravel::auth::{Authenticatable, RememberToken};
use laravel::hash::PasswordHash;
use laravel::mail::Address;
use laravel::model::{HasMany, model};
use laravel::time::Timestamp;

use super::{Comment, Link};

#[model]
#[derive(Authenticatable)]
pub struct User {
    pub id: i64,
    pub name: String,
    /// Kept out of JSON and views, so the public API doesn't publish members' addresses.
    #[serde(skip_serializing)]
    pub email: String,
    #[serde(skip)]
    pub password: PasswordHash,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    #[has_many]
    pub links: HasMany<Link>,
    #[has_many]
    pub comments: HasMany<Comment>,
}

impl From<&User> for Address {
    fn from(user: &User) -> Self {
        Self::new(&user.email)
    }
}
