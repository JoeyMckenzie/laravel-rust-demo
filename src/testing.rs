use laravel::Application;

/// The application each `#[laravel::test]` gets: an in-memory SQLite database, migrated fresh,
/// with queued work run inline.
pub fn create() -> Application {
    crate::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        // `for_testing` only fills in what `.env` leaves unset, so pin what tests rely on, as
        // `phpunit.xml` does in a PHP application.
        .with_envs([
            ("DB_CONNECTION", "sqlite"),
            ("DATABASE_URL", "sqlite::memory:"),
            ("QUEUE_CONNECTION", "sync"),
            ("MAIL_MAILER", "log"),
            ("CACHE_STORE", "memory"),
            ("WORKFLOW_STORE", "memory"),
        ])
        .refresh_database()
        .create()
}
