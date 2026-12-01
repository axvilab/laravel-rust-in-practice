use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;
use laravel::routing::{Action, resource};

use crate::http::handlers::{feeds, posts, sessions, subscribers, tags};

pub fn routes(route: &mut Router) {
    route.get("/", posts::index);
    route.get("/posts/{post}", posts::show);
    route.get("/tags/{tag}", tags::show);
    route.post("/subscribers", subscribers::store);
    route.get("/feed.xml", feeds::rss);
    route.get("/sitemap.xml", feeds::sitemap);

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", sessions::create);
        route.post("/login", sessions::store);
    });

    route.middleware(Authenticate).group(|route| {
        route.post("/logout", sessions::destroy);

        route.prefix("/admin").group(|route| {
            use crate::http::handlers::admin::posts;

            route.redirect("/", "/admin/posts");
            resource!(posts).except([Action::Show]);
        });
    });

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
