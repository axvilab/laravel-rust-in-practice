use laravel::inertia::{self, Props, props};
use laravel::prelude::*;

use crate::models::User;

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    /// Props every Inertia page gets, like `View::share` for templates.
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let user: Option<User> = request.user().await?;

        Ok(props! {
            app_name => laravel::config().app.name.clone(),
            user => user.map(|user| user.name),
        })
    }
}
