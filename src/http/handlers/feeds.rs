use laravel::cache;
use laravel::prelude::*;
use laravel::view::View;
use rss::{CategoryBuilder, ChannelBuilder, GuidBuilder, ItemBuilder};
use serde::Serialize;

use crate::http::handlers::posts;
use crate::models::{Post, Tag};
use crate::support::blog_cache;

const RFC_2822: &str = "%a, %d %b %Y %H:%M:%S +0000";

pub async fn rss() -> laravel::Result<Response> {
    let xml: String = cache::remember(blog_cache::RSS, 10.minutes(), build_rss).await?;

    Ok(xml.with_header("content-type", "application/rss+xml; charset=utf-8"))
}

async fn build_rss() -> laravel::Result<String> {
    let posts = Post::query()
        .filter(Post::is_published())
        .with(Post::tags)
        .order_by(Post::published_at.desc())
        .limit(20)
        .get()
        .await?;

    let mut items = Vec::with_capacity(posts.len());

    for post in &posts {
        let url = route!(posts::show, post)?;
        let categories = post
            .tags
            .iter()
            .map(|tag| CategoryBuilder::default().name(tag.name.clone()).build())
            .collect::<Vec<_>>();

        items.push(
            ItemBuilder::default()
                .title(post.title.clone())
                .link(url.clone())
                .guid(GuidBuilder::default().value(url).permalink(true).build())
                .description(post.excerpt.clone())
                .pub_date(post.published_at.map(|at| at.strftime(RFC_2822).to_string()))
                .categories(categories)
                .build(),
        );
    }

    let config = laravel::config();
    let channel = ChannelBuilder::default()
        .title(config.app.name.clone())
        .link(laravel::url::to("/"))
        .description(format!("New posts from {}", config.app.name))
        .language("en".to_owned())
        .items(items)
        .build();

    Ok(channel.to_string())
}

#[derive(Serialize)]
struct Entry {
    url: String,
    updated_at: String,
}

pub async fn sitemap() -> laravel::Result<View> {
    let posts = Post::query()
        .filter(Post::is_published())
        .order_by(Post::published_at.desc())
        .get()
        .await?;
    let tags = Tag::query()
        .has_where(Tag::posts, Post::is_published())
        .order_by(Tag::name)
        .get()
        .await?;

    let mut entries = Vec::with_capacity(posts.len() + tags.len());

    for post in &posts {
        entries.push(Entry {
            url: route!(posts::show, post)?,
            updated_at: post.updated_at.strftime("%Y-%m-%d").to_string(),
        });
    }

    for tag in &tags {
        entries.push(Entry {
            url: route!(crate::http::handlers::tags::show, tag)?,
            updated_at: tag.updated_at.strftime("%Y-%m-%d").to_string(),
        });
    }

    let home = laravel::url::to("/");

    Ok(view("feeds.sitemap", data! { home, entries })
        .with_header("content-type", "application/xml; charset=utf-8"))
}
