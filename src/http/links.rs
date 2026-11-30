use laravel::auth::{self, Authenticated};
use laravel::cache;
use laravel::model::create;
use laravel::prelude::*;
use laravel::view::View;

use crate::models::{Comment, Link, User};
use crate::policies::LinkPolicy;

#[laravel::input]
#[validate(authenticated)]
pub struct StoreLink {
    #[validate(required, max_length = 120)]
    pub title: String,
    #[validate(required, url, max_length = 2000, unique(Link::url), messages(unique = "Someone already posted that link."))]
    pub url: String,
}

#[derive(serde::Serialize, serde::Deserialize)]
pub struct Stats {
    pub links: u64,
    pub comments: u64,
    pub members: u64,
}

#[auth::page(home)]
pub async fn index() -> laravel::Result<View> {
    let links = Link::query()
        .with(Link::user)
        .with_count(Link::comments)
        .latest(Link::created_at)
        .paginate(10)
        .await?;

    // Counting every row on each page view is wasteful, so remember the totals for a minute.
    let stats: Stats = cache::remember("stats", 1.minute(), || async {
        Ok(Stats {
            links: Link::query().count().await?,
            comments: Comment::query().count().await?,
            members: User::query().count().await?,
        })
    })
    .await?;

    Ok(view("links.index", data! { links, stats }))
}

pub async fn show(mut link: Link) -> laravel::Result<View> {
    link.load(Link::user).await?;
    let comments = Comment::query()
        .with(Comment::user)
        .filter(Comment::link_id.eq(link.id))
        .oldest(Comment::created_at)
        .get()
        .await?;

    Ok(view("links.show", data! { link, comments }))
}

pub async fn store(user: Authenticated<User>, Valid(form): Valid<StoreLink>) -> laravel::Result<Redirect> {
    let link = create!(Link {
        title: form.title,
        url: form.url,
        user: &*user,
    })
    .await?;

    Ok(Redirect::route(show, link.id).with("status", "Link posted."))
}

pub async fn destroy(user: Authenticated<User>, link: Link) -> laravel::Result<Redirect> {
    user.authorize(LinkPolicy::delete, &link).await?;
    link.delete().await?;

    Ok(Redirect::route(index, ()).with("status", "Link deleted."))
}
