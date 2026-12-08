use laravel::event::{Event, listener};
use laravel::model::{Created, Deleted, Updated};

use crate::models::Post;
use crate::support::blog_cache;

#[listener]
pub async fn post_created(_event: Event<Created<Post>>) -> laravel::Result<()> {
    blog_cache::flush().await
}

#[listener]
pub async fn post_updated(_event: Event<Updated<Post>>) -> laravel::Result<()> {
    blog_cache::flush().await
}

#[listener]
pub async fn post_deleted(_event: Event<Deleted<Post>>) -> laravel::Result<()> {
    blog_cache::flush().await
}
