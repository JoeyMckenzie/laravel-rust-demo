use laravel::auth::{Access, policy};

use crate::models::{Link, User};

pub struct LinkPolicy;

#[policy]
impl LinkPolicy {
    pub fn delete(user: &User, link: &Link) -> Access {
        if user.id == link.user_id {
            Access::allow()
        } else {
            Access::deny("Only the person who posted a link can delete it.")
        }
    }
}
