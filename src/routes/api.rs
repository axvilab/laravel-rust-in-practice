use laravel::auth::Authenticate;
use laravel::http::middleware::Throttle;
use laravel::prelude::*;

use crate::http::handlers::api::posts;
use crate::services::ApiTokens;

pub fn routes(route: &mut Router) {
    route.middleware(Throttle::per_minute(60)).group(|route| {
        route.get("/posts", posts::index);
        route.get("/posts/{post}", posts::show);

        route
            .post("/posts", posts::store)
            .middleware(Authenticate::via::<ApiTokens>());
    });

    route.fallback(async || laravel::abort(404));
}
