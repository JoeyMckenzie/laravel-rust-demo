//! Feature tests: each one gets its own application and an empty, migrated in-memory database.
//!
//! Fixtures are created `quietly()`, so only the code under test fires model events.
//! Otherwise every factory-made link would queue a title fetch and every user an onboarding run.

use app::events::CommentPosted;
use app::jobs::FetchPageTitle;
use app::mail::{FirstLinkNudge, NewComment, Welcome};
use app::models::{Comment, Link, User};
use app::workflows::Onboarding;
use laravel::http::client;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;
use laravel::{event, mail, queue, workflow};
use serde_json::json;

#[laravel::test]
async fn guests_see_the_board_but_cannot_post(app: Application) -> laravel::Result<()> {
    let link = Link::factory().create().quietly().await?;

    app.get("/").await.assert_ok().assert_see(&link.title).assert_dont_see("Post link");
    app.post("/links")
        .form(json!({ "title": "Rust", "url": "https://www.rust-lang.org" }))
        .await
        .assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn registering_logs_the_user_in_and_starts_onboarding(app: Application) {
    let workflows = workflow::fake();

    app.post("/register")
        .form(json!({
            "name": "Joey",
            "email": "joey@example.com",
            "password": "correct-horse-9",
            "password_confirmation": "correct-horse-9",
        }))
        .await
        .assert_redirect_to("/")
        .assert_authenticated();

    app.assert_database_has("users", json!({ "email": "joey@example.com" })).await;
    workflows.assert_started::<Onboarding>();
}

#[laravel::test]
async fn registration_rejects_a_taken_email(app: Application) -> laravel::Result<()> {
    let taken = User::factory().create().quietly().await?;

    app.post("/register")
        .from("/register")
        .form(json!({
            "name": "Copycat",
            "email": taken.email,
            "password": "short",
            "password_confirmation": "different",
        }))
        .await
        .assert_redirect_back()
        .assert_invalid_in("register", &["email", "password"])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn posting_a_link_queues_a_title_fetch(app: Application) -> laravel::Result<()> {
    let queue = queue::fake();
    let user = User::factory().create().quietly().await?;

    app.post("/links")
        .acting_as(&user)
        .form(json!({ "title": "Rust", "url": "https://www.rust-lang.org" }))
        .await
        .assert_redirect()
        .assert_session_has("status", "Link posted.");

    let link = Link::query().first_or_fail().await?;
    assert_eq!(link.user_id, user.id);
    queue.assert_pushed_where::<FetchPageTitle>(|job| job.link_id == link.id);

    Ok(())
}

#[laravel::test]
async fn the_same_url_cannot_be_posted_twice(app: Application) -> laravel::Result<()> {
    let existing = Link::factory().create().quietly().await?;
    let user = User::factory().create().quietly().await?;

    app.post("/links")
        .acting_as(&user)
        .from("/")
        .form(json!({ "title": "Again", "url": existing.url }))
        .await
        .assert_redirect_back()
        .assert_invalid_messages(&[("url", "Someone already posted that link.")]);

    Ok(())
}

#[laravel::test]
async fn the_title_job_stores_the_pages_title(app: Application) -> laravel::Result<()> {
    let http = client::fake().with("https://example.com/*", "<html><title>Example  Domain</title></html>");
    let link = Link::factory().create().quietly().await?;

    app.job(FetchPageTitle { link_id: link.id }).await.assert_succeeded();

    assert_eq!(link.fresh().await?.unwrap().page_title.as_deref(), Some("Example Domain"));
    http.assert_sent(|request| request.header("user-agent") == Some("Linkboard/0.1"));

    Ok(())
}

#[laravel::test]
async fn only_the_owner_can_delete_a_link(app: Application) -> laravel::Result<()> {
    let link = Link::factory().create().quietly().await?;
    let stranger = User::factory().create().quietly().await?;
    let owner = User::find_or_fail(link.user_id).await?;

    app.delete(&format!("/links/{}", link.id)).acting_as(&stranger).await.assert_forbidden();
    app.delete(&format!("/links/{}", link.id)).acting_as(&owner).await.assert_redirect_to("/");

    app.assert_database_missing("links", json!({ "id": link.id })).await;

    Ok(())
}

#[laravel::test]
async fn commenting_dispatches_an_event(app: Application) -> laravel::Result<()> {
    let events = event::fake().only::<CommentPosted>();
    let link = Link::factory().create().quietly().await?;
    let user = User::factory().create().quietly().await?;

    app.post(&format!("/links/{}/comments", link.id))
        .acting_as(&user)
        .form(json!({ "body": "Nice find" }))
        .await
        .assert_redirect_to(&format!("/links/{}", link.id));

    let comment = Comment::query().first_or_fail().await?;
    events.assert_dispatched_where::<CommentPosted>(|event| event.comment_id == comment.id);

    Ok(())
}

#[laravel::test]
async fn the_link_owner_is_emailed_about_other_peoples_comments(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let link = Link::factory().create().quietly().await?;
    let owner = User::find_or_fail(link.user_id).await?;
    let commenter = User::factory().create().quietly().await?;

    // Tests run queued work inline, so the queued listener has sent the mail when `post` returns.
    for author in [&commenter, &owner] {
        app.post(&format!("/links/{}/comments", link.id))
            .acting_as(author)
            .form(json!({ "body": "Nice find" }))
            .await
            .assert_redirect();
    }

    mail.assert_sent_times::<NewComment>(1);
    mail.assert_sent_where::<NewComment>(|sent| sent.has_to(&owner.email) && sent.mailable().commenter == commenter.name);

    Ok(())
}

#[laravel::test]
async fn onboarding_nudges_members_who_have_not_posted_after_a_day(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().quietly().await?;
    let mail = mail::fake();

    let run = app.workflow(Onboarding { user_id: user.id }).await;
    run.assert_step_ran("send welcome email").assert_sleeping();
    mail.assert_sent::<Welcome>();
    mail.assert_not_sent::<FirstLinkNudge>();

    app.travel(1.day());
    run.advance().await;

    run.assert_completed().assert_step_ran("nudge if no links");
    mail.assert_sent::<FirstLinkNudge>();

    Ok(())
}

#[laravel::test]
async fn pruning_deletes_old_links_without_comments(app: Application) -> laravel::Result<()> {
    let stale = Link::factory().create().quietly().await?;
    let discussed = Link::factory().has(Link::comments, Comment::factory()).create().quietly().await?;

    app.travel(31.days());
    let fresh = Link::factory().create().quietly().await?;

    // `console.info` writes to stderr, which keeps stdout clean for piping.
    app.command("links:prune --dry-run").await.assert_successful().assert_error_output_contains("1 links would be pruned.");
    app.command("links:prune").await.assert_successful().assert_error_output_contains("Pruned 1 links.");

    assert!(Link::find(stale.id).await?.is_none());
    assert!(Link::find(discussed.id).await?.is_some());
    assert!(Link::find(fresh.id).await?.is_some());

    Ok(())
}

#[laravel::test]
async fn the_api_lists_links_as_json(app: Application) -> laravel::Result<()> {
    Link::factory().count(12).create().quietly().await?;

    app.get("/api/links")
        .await
        .assert_ok()
        .assert_json_count_at("data", 10)
        .assert_json_path("total", 12)
        .assert_json_path("data.0.comments_count", 0)
        .assert_json_missing_path("data.0.user.password")
        .assert_json_missing_path("data.0.user.email");

    Ok(())
}
