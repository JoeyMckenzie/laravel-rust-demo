use laravel::auth::Auth;
use laravel::http::{Next, Request, Response, middleware};

use crate::models::User;

/// Give every view the signed-in user as `auth_user`, or `none` for a guest.
#[middleware]
pub async fn share_user(auth: Auth<User>, request: Request, next: Next) -> laravel::Result<Response> {
    laravel::view::share("auth_user", auth.user().await?);

    Ok(next.run(request).await)
}
