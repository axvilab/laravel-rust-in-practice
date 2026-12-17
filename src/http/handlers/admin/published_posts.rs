use laravel::model::update;
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::view::View;

use crate::models::{Post, PostPolicy, User};

/// POST /admin/posts/{post}/published: publish right now
pub async fn store(Authenticated(user): Authenticated<User>, mut post: Post) -> laravel::Result<View> {
    user.authorize(PostPolicy::update, &post).await?;

    post.publish().await?;

    Ok(view("admin.posts.row", data! { post }))
}

/// DELETE /admin/posts/{post}/published: back to drafts
pub async fn destroy(Authenticated(user): Authenticated<User>, mut post: Post) -> laravel::Result<View> {
    user.authorize(PostPolicy::update, &post).await?;

    update!(post { published_at: None::<Timestamp> }).await?;

    Ok(view("admin.posts.row", data! { post }))
}
