use laravel::Application;
use laravel::foundation::ApplicationBuilder;
use laravel::model;

use crate::http::middleware::share_user;
use crate::models::User;
use crate::routes;

/// The application, as `main` runs it and as tests build on it.
pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_middleware(|middleware, _| {
            middleware.web(|web| {
                web.append(share_user);
            });
        })
        .with_routing(|routing, _| {
            routing.web(routes::web).api(routes::api).health("/up");
        })
        .with_migrations(laravel::db::migrations!("database/migrations"))
}
