# Linkboard

A small link board built to try out Laravel for Rust (`laravel-rust` 0.1.0). The framework is a
path dependency on `../laravel-rust`.

```sh
cp .env.example .env
cargo run -- key:generate
cargo run -- migrate --seed      # demo@example.com / password
cargo run -- serve               # http://127.0.0.1:8000
cargo run -- queue:work          # in a second terminal: title fetches, comment emails, onboarding
cargo test
```

Mail goes to the log, so emails show up in the worker's output.

| Feature | Where |
| --- | --- |
| Bootstrap, middleware, auth guard | `src/app.rs` |
| Routes, groups, throttling | `src/routes/mod.rs` |
| Models, relations, factories | `src/models/` |
| Migrations | `database/migrations/` |
| Validated forms, redirects, flash | `src/http/` |
| Policy | `src/policies.rs` |
| Jinja views and a macro "component" | `resources/views/` |
| Typed config section | `src/config.rs` |
| Container singleton, HTTP client | `src/services.rs` |
| Queued job | `src/jobs.rs` |
| Events, model events, queued listener | `src/events.rs` |
| Mailables | `src/mail.rs`, `resources/views/mail/` |
| Durable workflow | `src/workflows.rs` |
| Console command, schedule | `src/console.rs` |
| Cache | `src/http/links.rs` |
| Seeder | `src/seeders.rs` |
| Tests | `tests/feature.rs`, `src/testing.rs` |
