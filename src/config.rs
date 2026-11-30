use laravel::config::Section;

/// Linkboard's own settings, read from the environment like the framework's sections.
#[derive(Clone, Section)]
pub struct Linkboard {
    /// Links with no comments are pruned once they're this many days old.
    #[env("LINKBOARD_PRUNE_AFTER_DAYS", default = 30)]
    pub prune_after_days: i64,
    /// The `User-Agent` sent when fetching a posted link's page title.
    #[env("LINKBOARD_USER_AGENT", default = "Linkboard/0.1")]
    pub user_agent: String,
}
