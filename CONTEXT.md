# Root

There are no comments in the source. Context lives in a `CONTEXT.md` in each folder that has
something worth explaining.

- `devenv.nix` pins Rust 1.99.0 because `laravel-rust` declares `rust-version = "1.99"`. Pinning
  an exact version is what the `rust-overlay` input in `devenv.yaml` is for.
- The `sqlite` package is only for inspecting `database/database.sqlite` by hand. The app links
  its own bundled copy.
- The `app:setup` task runs once before the processes start. It builds, creates `.env` from
  `.env.example` if it is missing, generates an app key if there isn't one, and migrates.
- `dotenv.disableHint` is set because the app reads `.env` itself, so devenv doesn't need to.
- `build.rs` tells Cargo to rebuild when `database/migrations` changes. Cargo can't watch a
  directory on behalf of the `migrations!` macro, so a new migration would otherwise be missed.
- `docs/demo.gif` is a recording of registering, posting a link and commenting.
