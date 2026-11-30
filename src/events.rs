use laravel::event::{Event, listener};
use laravel::mail;
use laravel::model::Created;
use laravel::prelude::*;
use laravel::queue::Queueable;

use crate::jobs::FetchPageTitle;
use crate::mail::NewComment;
use crate::models::{Comment, Link, User};
use crate::workflows::Onboarding;

/// Someone commented on a link. Dispatched by the comments handler.
#[derive(laravel::event::Event, Queueable)]
pub struct CommentPosted {
    pub comment_id: i64,
}

/// A model event: the framework dispatches `Created<Link>` after the insert commits.
#[listener]
async fn fetch_page_title(event: Event<Created<Link>>) -> laravel::Result<()> {
    FetchPageTitle { link_id: event.model.id }.dispatch().await?;

    Ok(())
}

#[listener]
async fn start_onboarding(event: Event<Created<User>>) -> laravel::Result<()> {
    Onboarding { user_id: event.model.id }.start().await?;

    Ok(())
}

/// A queued listener: it runs on a queue worker, so the commenter's request doesn't wait for mail.
#[listener(queued, tries = 3)]
async fn email_link_owner(event: Event<CommentPosted>) -> laravel::Result<()> {
    let Some(comment) = Comment::query()
        .with(Comment::user)
        .with(Comment::link.with(Link::user))
        .find(event.comment_id)
        .await?
    else {
        return Ok(());
    };
    let (link, commenter) = (&*comment.link, &*comment.user);

    // Nobody needs an email about their own comment.
    if link.user_id == comment.user_id {
        return Ok(());
    }

    mail::to(&*link.user)
        .send(NewComment {
            link_title: link.title.clone(),
            commenter: commenter.name.clone(),
            body: comment.body.clone(),
            url: laravel::url::route(crate::http::links::show, link.id)?,
        })
        .await?;

    Ok(())
}
