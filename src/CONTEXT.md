# src

The crate must be named `app`. The framework's auto-discovery of listeners, commands, schedules,
seeders, config sections and container services is keyed on that name, which is why none of them
are registered by hand.

| File | What to know |
| --- | --- |
| `app.rs` | Builds the application. `main` runs it and tests build on it. |
| `testing.rs` | The application each `#[laravel::test]` gets: an in-memory SQLite database, migrated fresh, with queued work run inline. `for_testing` only fills in what `.env` leaves unset, so the test environment is pinned here, the way `phpunit.xml` does it in PHP. |
| `config.rs` | `Linkboard`, the app's own settings, read from the environment like the framework's sections. `prune_after_days`: links with no comments are pruned once they are this old. `user_agent`: sent when fetching a posted link's page title. |
| `services.rs` | `PageTitles` reads the `<title>` of a web page. The container builds one and shares it. |
| `jobs.rs` | `FetchPageTitle` fetches a posted link's page and stores its `<title>`. It returns quietly if the link was deleted while the job waited in the queue. |
| `events.rs` | `CommentPosted` is dispatched by the comments handler. The `Created<Link>` and `Created<User>` listeners are model events, which the framework dispatches after the insert commits. `email_link_owner` is a queued listener, so the commenter's request doesn't wait for mail, and it skips people commenting on their own link. |
| `mail.rs` | `NewComment` goes to a link's owner when someone else comments on it. |
| `workflows.rs` | `Onboarding` runs after someone registers: a welcome email now, and a nudge a day later if they still haven't posted. The run survives deploys and restarts, because each finished step is recorded and never runs twice. |
| `console.rs` | `links:prune` deletes old links nobody commented on. Its help text is set with `#[doc = ".."]` and `#[arg(help = "..")]`; a `///` comment would do the same job. `console.info` writes to stderr, which keeps stdout clean for piping. |
| `seeders.rs` | `cargo run -- db:seed` runs `database`. Events are off, so seeding queues no jobs or emails. |
