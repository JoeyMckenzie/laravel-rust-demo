# src/http

- `api.rs` serves `GET /api/links`: the newest links as JSON, a page at a time.
- `middleware.rs` gives every view the signed-in user as `auth_user`, or `none` for a guest. The
  framework has no built-in equivalent of Blade's `auth()` helper in views.
- `links.rs` caches the totals shown on the index page for a minute, because counting every row
  on each page view is wasteful.
