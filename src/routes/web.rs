use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::feature::RequireFeature;
use laravel::head::{Head, Robots};
use laravel::http::middleware::{Throttle, ValidateSignature};
use laravel::prelude::*;
use laravel::routing::{Action, resource};

use crate::features;
use crate::http::handlers::{comments, feeds, posts, search, sessions, subscribers, subscriptions, tags};

pub fn routes(route: &mut Router) {
    route.get("/", posts::index);
    route.get("/posts/{post}", posts::show);
    route.get("/tags/{tag}", tags::show);
    route.get("/search", search::index);
    route
        .post("/posts/{post}/comments", comments::store)
        .middleware(RequireFeature::new(features::comments))
        .middleware(Throttle::per_minute(10).bucket("comments"));
    route
        .get("/posts/{post}/comments", comments::index)
        .middleware(RequireFeature::new(features::comments));
    route
        .post("/subscribers", subscribers::store)
        .middleware(Throttle::per_minute(5).bucket("subscribe"));
    route.middleware(ValidateSignature).group(|route| {
        route.get("/subscriptions/{subscriber}", subscriptions::show);
        route.post("/subscriptions/{subscriber}", subscriptions::store);
    });
    route.get("/feed.xml", feeds::rss);
    route.get("/sitemap.xml", feeds::sitemap);

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route
            .get("/login", sessions::create)
            .with_head(Head::new().title("Log in").robots(Robots::None));
        route.post("/login", sessions::store);
    });

    route.middleware(Authenticate).group(|route| {
        route.post("/logout", sessions::destroy);

        route.with_head(Head::new().robots(Robots::None)).prefix("/admin").group(|route| {
            use crate::http::handlers::admin::posts;

            use crate::http::handlers::admin::{dashboard, drafts, published_posts};

            route.get("/dashboard", dashboard::show);
            route.post("/drafts", drafts::store).precognitive();

            route.redirect("/", "/admin/posts");
            resource!(posts).except([Action::Show]);
            route.post("/posts/{post}/published", published_posts::store);
            route.delete("/posts/{post}/published", published_posts::destroy);
        });
    });

    route.fallback(async || laravel::abort(404));
}
