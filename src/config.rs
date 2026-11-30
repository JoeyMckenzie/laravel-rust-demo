use laravel::config::Section;

#[derive(Clone, Section)]
pub struct Linkboard {
    #[env("LINKBOARD_PRUNE_AFTER_DAYS", default = 30)]
    pub prune_after_days: i64,
    #[env("LINKBOARD_USER_AGENT", default = "Linkboard/0.1")]
    pub user_agent: String,
}
