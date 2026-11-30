use laravel::model::{BelongsTo, HasMany, model};
use laravel::time::Timestamp;

use super::{Comment, User};

#[model]
pub struct Link {
    pub id: i64,
    pub user_id: i64,
    pub url: String,
    pub title: String,
    /// The page's own `<title>`, which the `FetchPageTitle` job fills in after the link is posted.
    pub page_title: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    #[belongs_to]
    pub user: BelongsTo<User>,
    #[has_many]
    pub comments: HasMany<Comment>,
}
