use laravel::cache;
use laravel::prelude::*;
use serde::{Deserialize, Serialize};

use crate::models::{Post, Tag};

pub const TAG_CLOUD: &str = "blog:tag-cloud";
pub const RSS: &str = "blog:rss";

#[derive(Serialize, Deserialize)]
pub struct TagCount {
    pub name: String,
    pub slug: String,
    pub posts_count: u64,
}

/// Tags that have published posts, with the number of those posts.
pub async fn tag_cloud() -> laravel::Result<Vec<TagCount>> {
    cache::remember(TAG_CLOUD, 1.hour(), async || {
        let tags = Tag::query()
            .has_where(Tag::posts, Post::is_published())
            .with_count(Tag::posts.query(|posts| posts.filter(Post::is_published())))
            .order_by(Tag::name)
            .get()
            .await?;

        Ok(tags
            .into_iter()
            .map(|tag| TagCount {
                posts_count: tag.posts.count(),
                name: tag.name,
                slug: tag.slug,
            })
            .collect())
    })
    .await
}

/// Forget everything built from posts, so the next request rebuilds it.
pub async fn flush() -> laravel::Result<()> {
    cache::forget(TAG_CLOUD).await?;
    cache::forget(RSS).await?;

    Ok(())
}
