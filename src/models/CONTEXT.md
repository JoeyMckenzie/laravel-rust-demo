# src/models

- `User.email` is kept out of JSON and views (`skip_serializing`), so the public API doesn't
  publish members' addresses.
- `Link.page_title` is the page's own `<title>`. It starts empty and the `FetchPageTitle` job
  fills it in after the link is posted.
- Creating a `Link` or a `User` fires a model event with real side effects (a title fetch, an
  onboarding workflow). Use `.create().quietly()` when you only want the row.
