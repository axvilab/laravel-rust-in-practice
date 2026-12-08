use laravel::foundation::ApplicationBuilder;
use laravel::head::{Head, OgType, Robots};
use laravel::{Application, inertia, model};
use laravel_comments::CommentsServiceProvider;

use crate::admin;
use crate::config::realtime::Realtime;
use crate::http::middleware::{HandleInertiaRequests, share_current_user};
use crate::models::User;
use crate::routes;

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(migrations())
        .with_schema(laravel::db::schema!("database/schema"))
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
            auth.tokens().prefix("notes_");
        })
        .with_providers(|providers| {
            providers.add(admin::panel());
            providers.add(CommentsServiceProvider::new());
        })
        .with_routing(|routing, _| {
            routing
                .web(routes::web::routes)
                .api(routes::api::routes)
                .channels(routes::channels::routes)
                .health("/up");
        })
        .with_head(|head, config| {
            head.defaults(
                Head::new()
                    .title_template(format!("%s · {}", config.app.name))
                    .description("Notes on Rust and Laravel.")
                    .canonical_with_query(["page"])
                    .og_type(OgType::Website)
                    .og_site_name(&config.app.name),
            );

            head.errors(Head::new().robots([Robots::NoIndex, Robots::Follow]));
        })
        .with_views(|views, config| {
            views.share("realtime", config.section::<Realtime>().clone());
        })
        .with_middleware(|middleware, config| {
            // Behind Caddy/nginx/Traefik in production: trust it for the client IP and https URLs...
            if config.app.env.is_production() {
                middleware.trust_proxies(["172.16.0.0/12", "10.0.0.0/8"]);
            }

            middleware.web(|web| {
                web.append(inertia::middleware(HandleInertiaRequests))
                    .append(share_current_user);
            });
        })
}

pub fn create() -> Application {
    configure().create()
}
