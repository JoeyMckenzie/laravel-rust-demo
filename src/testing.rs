use laravel::Application;

pub fn create() -> Application {
    crate::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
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
