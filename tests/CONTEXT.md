# tests

Each feature test gets its own application and an empty, migrated in-memory database (see
`src/testing.rs`).

- Fixtures are created `quietly()`, so only the code under test fires model events. Otherwise
  every factory-made link would queue a title fetch and every user an onboarding run.
- Queued work runs inline, so a queued listener has already sent its mail when `post` returns.
- Console tests assert on error output, because `console.info` writes to stderr.
