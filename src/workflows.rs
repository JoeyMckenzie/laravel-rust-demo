use laravel::mail;
use laravel::prelude::*;
use laravel::queue::Queueable;
use laravel::workflow::{Run, workflow};

use crate::mail::{FirstLinkNudge, Welcome};
use crate::models::{Link, User};

/// What happens after someone registers: a welcome email now, and a nudge a day later if they
/// still haven't posted. The run survives deploys and restarts, because each finished step is
/// recorded and never runs twice.
#[derive(Queueable)]
pub struct Onboarding {
    pub user_id: i64,
}

#[workflow]
impl Onboarding {
    async fn handle(self, run: &Run) -> laravel::Result<()> {
        run.step("send welcome email", self.send_welcome()).await?;
        run.sleep(1.day()).await?;
        run.step("nudge if no links", self.nudge_if_no_links()).await
    }

    async fn send_welcome(&self) -> laravel::Result<()> {
        let user = User::find_or_fail(self.user_id).await?;

        mail::to(&user).send(Welcome { name: user.name.clone() }).await?;

        Ok(())
    }

    async fn nudge_if_no_links(&self) -> laravel::Result<()> {
        let user = User::find_or_fail(self.user_id).await?;

        if Link::query().filter(Link::user_id.eq(user.id)).exists().await? {
            return Ok(());
        }

        mail::to(&user)
            .send(FirstLinkNudge {
                name: user.name.clone(),
                url: laravel::url::route(crate::http::links::index, ())?,
            })
            .await?;

        Ok(())
    }
}
