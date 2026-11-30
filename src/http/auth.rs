use laravel::auth::{self, Auth};
use laravel::hash::Password;
use laravel::model::create;
use laravel::prelude::*;
use laravel::view::View;

use crate::http::links;
use crate::models::User;

#[laravel::input]
#[validate(anyone, form = "register")]
pub struct Register {
    #[validate(required, max_length = 100)]
    pub name: String,
    #[validate(required, email, unique(User::email))]
    pub email: String,
    #[validate(required, password(min = 8), confirmed)]
    pub password: Password,
}

#[laravel::input]
#[validate(anyone, form = "login")]
pub struct Login {
    #[validate(required, email)]
    pub email: String,
    #[validate(required)]
    pub password: Password,
    #[serde(default)]
    pub remember: bool,
}

pub async fn show_register() -> View {
    view("auth.register", data! {})
}

pub async fn register(auth: Auth<User>, Valid(form): Valid<Register>) -> laravel::Result<Redirect> {
    let user = create!(User {
        name: form.name,
        email: form.email,
        password: form.password,
    })
    .await?;

    auth.login(&user).await?;

    Ok(Redirect::route(links::index, ()).with("status", "Welcome to Linkboard!"))
}

#[auth::page(login)]
pub async fn show_login() -> View {
    view("auth.login", data! {})
}

pub async fn login(auth: Auth<User>, Valid(form): Valid<Login>) -> laravel::Result<Redirect> {
    auth.attempt(&form.email, &form.password)
        .remember(form.remember)
        .await?;

    Ok(Redirect::intended(links::index, ()))
}

pub async fn logout(auth: Auth<User>) -> laravel::Result<Redirect> {
    auth.logout().await?;

    Ok(Redirect::to("/"))
}
