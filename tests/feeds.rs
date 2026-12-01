use app::models::{Post, Tag};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_feed_has_published_posts_with_categories(app: Application) -> laravel::Result<()> {
    let rust = create!(Tag { name: "Rust" }).await?;
    create!(Post::factory().published() { title: "Traits & generics" })
        .has(Post::tags, &rust)
        .await?;
    create!(Post::factory() { title: "Draft" }).await?;

    app.get("/feed.xml")
        .await
        .assert_ok()
        .assert_header("content-type", "application/rss+xml; charset=utf-8")
        .assert_see_html("<title>Traits &amp; generics</title>")
        .assert_see_html("<category>Rust</category>")
        .assert_dont_see("Draft");

    Ok(())
}

#[laravel::test]
async fn the_sitemap_lists_posts_and_tags(app: Application) -> laravel::Result<()> {
    let tag = create!(Tag { name: "SQL" }).await?;
    let post = Post::factory().published().has(Post::tags, &tag).create().await?;
    let draft = Post::factory().create().await?;

    app.get("/sitemap.xml")
        .await
        .assert_ok()
        .assert_header("content-type", "application/xml; charset=utf-8")
        .assert_see(&format!("/posts/{}", post.slug))
        .assert_see("/tags/sql")
        .assert_dont_see(&format!("/posts/{}", draft.slug));

    Ok(())
}

#[laravel::test]
async fn a_tag_with_only_drafts_is_not_in_the_sitemap(app: Application) -> laravel::Result<()> {
    let tag = create!(Tag { name: "Coming soon" }).await?;
    Post::factory().has(Post::tags, &tag).create().await?;

    app.get("/sitemap.xml")
        .await
        .assert_ok()
        .assert_dont_see("/tags/coming-soon");

    Ok(())
}
