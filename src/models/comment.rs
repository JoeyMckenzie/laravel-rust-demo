use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use super::{Link, User};

#[model]
pub struct Comment {
    pub id: i64,
    pub link_id: i64,
    pub user_id: i64,
    pub body: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    #[belongs_to]
    pub link: BelongsTo<Link>,
    #[belongs_to]
    pub user: BelongsTo<User>,
}
