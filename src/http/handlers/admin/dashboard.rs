use laravel::prelude::*;
use laravel::view::View;

use crate::models::{Post, User};

#[laravel::auth::page(home)]
pub async fn show(Authenticated(user): Authenticated<User>) -> laravel::Result<View> {
    let posts = user
        .posts()
        .order_by(Post::created_at.desc())
        .get()
        .await?;

    Ok(view("admin.dashboard", data! { user, posts }))
}
