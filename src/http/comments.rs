use laravel::auth::Authenticated;
use laravel::model::create;
use laravel::prelude::*;

use crate::events::CommentPosted;
use crate::http::links;
use crate::models::{Comment, Link, User};

#[laravel::input]
#[validate(authenticated)]
pub struct StoreComment {
    #[validate(required, max_length = 2000)]
    pub body: String,
}

pub async fn store(
    user: Authenticated<User>,
    link: Link,
    Valid(form): Valid<StoreComment>,
) -> laravel::Result<Redirect> {
    let comment = create!(Comment {
        body: form.body,
        link: &link,
        user: &*user,
    })
    .await?;

    CommentPosted { comment_id: comment.id }.dispatch().await?;

    Ok(Redirect::route(links::show, link.id).with("status", "Comment added."))
}
