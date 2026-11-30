use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::Throttle;
use laravel::routing::Router;

use crate::http::{api, auth, comments, links};

pub fn web(route: &mut Router) {
    route.get("/", links::index);
    route.get("/links/{link}", links::show);

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/register", auth::show_register);
        route.post("/register", auth::register);
        route.get("/login", auth::show_login);
        route.post("/login", auth::login).middleware(Throttle::per_minute(10));
    });

    route.middleware(Authenticate).group(|route| {
        route.post("/logout", auth::logout);
        route.post("/links", links::store);
        route.delete("/links/{link}", links::destroy);
        route.post("/links/{link}/comments", comments::store);
    });
}

pub fn api(route: &mut Router) {
    route.get("/links", api::index).middleware(Throttle::per_minute(60));
}
