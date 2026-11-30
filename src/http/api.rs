use laravel::pagination::Paginator;
use laravel::prelude::*;

use crate::models::Link;

pub async fn index() -> laravel::Result<Json<Paginator<Link>>> {
    let links = Link::query()
        .with(Link::user)
        .with_count(Link::comments)
        .latest(Link::created_at)
        .paginate(10)
        .await?;

    Ok(Json(links))
}
