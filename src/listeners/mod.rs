use laravel::event::{Event, listener};
use laravel::model::{Created, Deleted, Updated};

use crate::models::{Post, Tag};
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

// Nothing could change a tag before the panel. Now its name is in the cached tag cloud...
#[listener]
pub async fn tag_updated(_event: Event<Updated<Tag>>) -> laravel::Result<()> {
    blog_cache::flush().await
}

#[listener]
pub async fn tag_deleted(_event: Event<Deleted<Tag>>) -> laravel::Result<()> {
    blog_cache::flush().await
}
