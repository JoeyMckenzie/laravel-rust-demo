use laravel::container::Inject;
use laravel::model::update;
use laravel::queue::{Queueable, job};

use crate::models::Link;
use crate::services::PageTitles;

/// Fetch a posted link's page and remember its `<title>`.
#[derive(Queueable)]
pub struct FetchPageTitle {
    pub link_id: i64,
}

#[job(tries = 3, backoff = [5.seconds(), 30.seconds()], timeout = 20.seconds())]
impl FetchPageTitle {
    async fn handle(self, titles: Inject<PageTitles>) -> laravel::Result<()> {
        // The link may have been deleted while the job waited in the queue.
        let Some(mut link) = Link::find(self.link_id).await? else {
            return Ok(());
        };

        if let Some(title) = titles.fetch(&link.url).await? {
            update!(link { page_title: Some(title) }).await?;
        }

        Ok(())
    }
}
