use laravel::db::seeder;
use laravel::model::create;

use crate::models::{Comment, Link, User};

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    let demo = create!(User {
        name: "Demo User",
        email: "demo@example.com",
        password: "password",
    })
    .await?;

    Link::factory().count(3).for_(Link::user, &demo).create().await?;
    Link::factory()
        .count(12)
        .has(Link::comments, Comment::factory().count(2))
        .create()
        .await?;

    Ok(())
}
