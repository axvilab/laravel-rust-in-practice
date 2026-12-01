use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;

use crate::http::handlers::{admin, posts, sessions, tags};

pub fn routes(route: &mut Router) {
    route.get("/", posts::index);
    route.get("/posts/{post}", posts::show);
    route.get("/tags/{tag}", tags::show);

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", sessions::create);
        route.post("/login", sessions::store);
    });

    route.middleware(Authenticate).group(|route| {
        route.post("/logout", sessions::destroy);

        route.prefix("/admin").group(|route| {
            route.get("/", admin::dashboard::show);
        });
    });

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
