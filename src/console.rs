use laravel::config::Section;
use laravel::console::{Console, command};
use laravel::prelude::*;
use laravel::schedule::{self, Schedule};

use crate::config::Linkboard;
use crate::models::Link;

#[command("links:prune")]
#[doc = "Delete old links that nobody commented on"]
async fn prune_links(
    #[arg(long, help = "Report what would be deleted without deleting it")]
    dry_run: bool,
    config: Section<Linkboard>,
    console: &mut Console,
) -> laravel::Result<()> {
    let cutoff = laravel::now().minus(config.prune_after_days.days());
    let stale = Link::query()
        .filter(Link::created_at.lt(cutoff))
        .doesnt_have(Link::comments);

    if dry_run {
        console.info(format!("{} links would be pruned.", stale.count().await?));
    } else {
        console.info(format!("Pruned {} links.", stale.delete().await?));
    }

    Ok(())
}

#[schedule::tasks]
fn tasks(schedule: &mut Schedule) {
    schedule.command("links:prune").daily_at("03:00").without_overlapping();
}
