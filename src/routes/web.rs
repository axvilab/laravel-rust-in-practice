use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;

use crate::http::handlers::{posts, tags};

pub fn routes(route: &mut Router) {
    route.get("/", posts::index);
    route.get("/posts/{post}", posts::show);
    route.get("/tags/{tag}", tags::show);

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
