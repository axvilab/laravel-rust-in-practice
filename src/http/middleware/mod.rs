mod handle_inertia_requests;

use laravel::http::{Next, middleware};
use laravel::prelude::*;

use crate::models::User;

pub use handle_inertia_requests::HandleInertiaRequests;

#[middleware]
pub async fn share_current_user(request: Request, next: Next) -> laravel::Result<Response> {
    let user: Option<User> = request.user().await?;
    laravel::view::share("current_user", user);

    Ok(next.run(request).await)
}
