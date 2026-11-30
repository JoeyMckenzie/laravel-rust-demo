use laravel::pagination::Paginator;
use laravel::prelude::*;

use crate::models::Link;

/// `GET /api/links`: the newest links as JSON, a page at a time.
pub async fn index() -> laravel::Result<Json<Paginator<Link>>> {
    let links = Link::query()
        .with(Link::user)
        .with_count(Link::comments)
        .latest(Link::created_at)
        .paginate(10)
        .await?;

    Ok(Json(links))
}
