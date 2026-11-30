# Linkboard

![Registering, posting a link and commenting](docs/demo.gif)

A small link board I built to try Laravel for Rust (`laravel-rust` 0.1.0, unpacked at
`../laravel-rust`, no published docs yet). Users register, post links and comment. A queued job
fetches each link's page title, and a workflow emails new users.

## Run

```sh
devenv up              # build, migrate, then serve + queue worker + scheduler
cargo run -- db:seed   # demo@example.com / password
cargo test
```

The app is at http://127.0.0.1:8000. Mail goes to the log, so emails appear in the worker output.

## PHP to Rust

The compiled binary is artisan: `cargo run -- migrate` is `php artisan migrate`.

| Laravel (PHP) | Here | File |
| --- | --- | --- |
| `bootstrap/app.php` | `Application::configure()` | `src/app.rs` |
| `routes/web.php`, `api.php` | `routes::web`, `routes::api` | `src/routes/mod.rs` |
| Eloquent model | `#[model]` struct, `#[has_many]`, `#[belongs_to]` | `src/models/` |
| `Link::create([...])` | `create!(Link { .. })` | `src/http/links.rs` |
| Model factory | `#[factory(Link)]` | `src/models/factories.rs` |
| Migration | Rust file, forward only | `database/migrations/` |
| Form request | `#[laravel::input]` struct, taken as `Valid<T>` | `src/http/` |
| `$request->user()` | `Auth<User>`, `Authenticated<User>` | `src/http/` |
| Route model binding | A `Link` argument on the handler | `src/http/links.rs` |
| Policy | `#[policy] impl LinkPolicy` | `src/policies.rs` |
| Blade | Jinja templates; a macro stands in for a component | `resources/views/` |
| `config/*.php` | `#[derive(Section)]` struct | `src/config.rs` |
| Service provider binding | `#[singleton]` function | `src/services.rs` |
| `Http::get()` | `client::get()` | `src/services.rs` |
| Job | `#[job(tries = 3, ..)]` | `src/jobs.rs` |
| Event, listener, `ShouldQueue` | `Event`, `#[listener]`, `#[listener(queued)]` | `src/events.rs` |
| Mailable | `#[derive(Mailable)]` | `src/mail.rs` |
| Artisan command, `routes/console.php` | `#[command]`, `#[schedule::tasks]` | `src/console.rs` |
| `Cache::remember()` | `cache::remember()` | `src/http/links.rs` |
| Seeder | `#[seeder(default)]` | `src/seeders.rs` |
| Feature test, `phpunit.xml` | `#[laravel::test]`, pinned env | `tests/feature.rs`, `src/testing.rs` |
| No equivalent | Durable workflow, `#[workflow]` | `src/workflows.rs` |

## Differences that bit me

- The crate must be named `app`. Auto-discovery of listeners, commands, seeders and services
  depends on that name.
- Strings become types. Routes are named by their handler function, and columns are constants
  like `Link::created_at`.
- An unloaded relation panics. Load it with `.with(Link::user)` first.
- Migrations have no `down` and no rollback.
- Factories fire model events. Add `.quietly()` when you only want the row.
- Tests read `.env`, and `for_testing` only fills in unset variables.
- `console.info` writes to stderr.

Each folder's `CONTEXT.md` has the detail. The source has no comments.
