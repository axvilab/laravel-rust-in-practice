use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::prelude::*;
use laravel::validation::invalid;
use laravel::view::View;

use crate::http::handlers::admin;
use crate::models::User;

#[laravel::input]
#[validate(anyone)]
pub struct Login {
    #[transform(lowercase)]
    #[validate(required.message("Enter your email."), email.message("That doesn't look like an email."))]
    email: String,
    #[validate(required.message("Enter your password."))]
    password: Password,
    #[serde(default)]
    remember: bool,
}

#[laravel::auth::page(login)]
pub async fn create() -> View {
    view("sessions.create", ())
}

pub async fn store(auth: Auth<User>, login: Valid<Login>) -> laravel::Result<Redirect> {
    let Some(user) = auth.validate(&login.email, &login.password).await? else {
        invalid!(email => "Wrong email or password.");
    };

    auth.login(&user).remember(login.remember).await?;

    Ok(Redirect::intended(admin::dashboard::show, ()))
}

pub async fn destroy(auth: Auth<User>) -> laravel::Result<Redirect> {
    auth.logout().await?;

    Ok(Redirect::to("/"))
}
