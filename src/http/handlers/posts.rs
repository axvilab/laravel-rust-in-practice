use laravel::{feature, head};
use laravel::prelude::*;
use laravel::view::{Html, View};

use crate::features;
use crate::models::{Comment, Post};
use crate::support::blog_cache;

pub const PER_PAGE: u64 = 10;

pub async fn index() -> laravel::Result<View> {
    let posts = Post::query()
        .filter(Post::is_published())
        .with(Post::tags)
        .order_by(Post::published_at.desc())
        .order_by(Post::id.desc())
        .paginate(PER_PAGE)
        .await?;

    let tags = blog_cache::tag_cloud().await?;

    Ok(view("posts.index", data! { posts, tags }))
}

pub async fn show(mut post: Post) -> laravel::Result<View> {
    laravel::abort_if(!post.is_visible(), 404)?;

    post.load((Post::user, Post::tags)).await?;

    let comments_on = feature::active(features::comments).await?;

    if comments_on {
        post.load(Post::comments.query(|comments| comments.order_by(Comment::created_at))).await?;
    }

    head::merge(&post);

    let body = Html::raw(markdown::to_html(&post.body));

    Ok(view("posts.show", data! { post, comments_on }).with_html("body", body))
}
