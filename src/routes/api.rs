use laravel::auth::{Authenticate, RequireScopes};
use laravel::http::middleware::Throttle;
use laravel::prelude::*;

use crate::http::handlers::api::posts;

pub fn routes(route: &mut Router) {
    route.middleware(Throttle::per_minute(60)).group(|route| {
        route.get("/posts", posts::index);
        route.get("/posts/{post}", posts::show);

        route
            .post("/posts", posts::store)
            .middleware(Authenticate)
            .middleware(RequireScopes::all(["posts:create"]));
    });

    route.fallback(async || laravel::abort(404));
}
