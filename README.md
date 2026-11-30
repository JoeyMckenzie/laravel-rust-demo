# Linkboard

A small link board built to try out Laravel for Rust (`laravel-rust` 0.1.0). The framework is a
path dependency on `../laravel-rust`.

```sh
devenv up                        # build, migrate, then serve + queue worker + scheduler
cargo run -- db:seed             # optional: demo@example.com / password
cargo test
```

Without devenv:

```sh
cp .env.example .env
cargo run -- key:generate
cargo run -- migrate --seed      # demo@example.com / password
cargo run -- serve               # http://127.0.0.1:8000
cargo run -- queue:work          # in a second terminal: title fetches, comment emails, onboarding
cargo run -- schedule:work       # in a third: runs links:prune daily at 03:00 UTC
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

## Notes on the tooling

There are no comments in the source. Context lives here and in a `CONTEXT.md` in each folder
that has something worth explaining.

- `devenv.nix` pins Rust 1.99.0 because `laravel-rust` declares `rust-version = "1.99"`. Pinning
  an exact version is what the `rust-overlay` input in `devenv.yaml` is for.
- The `sqlite` package is only for inspecting `database/database.sqlite` by hand. The app links
  its own bundled copy.
- The `app:setup` task runs once before the processes start. It builds, creates `.env` from
  `.env.example` if it is missing, generates an app key if there isn't one, and migrates.
- `dotenv.disableHint` is set because the app reads `.env` itself, so devenv doesn't need to.
- `build.rs` tells Cargo to rebuild when `database/migrations` changes. Cargo can't watch a
  directory on behalf of the `migrations!` macro, so a new migration would otherwise be missed.
