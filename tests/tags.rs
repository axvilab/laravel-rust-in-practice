use app::models::{Post, Tag};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_tag_page_lists_its_published_posts(app: Application) -> laravel::Result<()> {
    let rust = create!(Tag { name: "Rust" }).await?;
    let other = create!(Tag { name: "PHP" }).await?;

    create!(Post::factory().published() { title: "About Rust" })
        .has(Post::tags, &rust)
        .await?;
    create!(Post::factory() { title: "A draft about Rust" })
        .has(Post::tags, &rust)
        .await?;
    create!(Post::factory().published() { title: "About PHP" })
        .has(Post::tags, &other)
        .await?;

    app.get("/tags/rust")
        .await
        .assert_ok()
        .assert_see("About Rust")
        .assert_dont_see("A draft about Rust")
        .assert_dont_see("About PHP");

    Ok(())
}

#[laravel::test]
async fn the_home_page_shows_tags(app: Application) -> laravel::Result<()> {
    let tags = Tag::factory().count(2).create().await?;
    Post::factory().published().has(Post::tags, &tags).create().await?;

    let response = app.get("/").await;

    response.assert_ok();
    for tag in &tags {
        response.assert_see(&format!("#{}", tag.name));
    }

    Ok(())
}

#[laravel::test]
async fn tag_links_use_the_slug(app: Application) -> laravel::Result<()> {
    let tag = create!(Tag { name: "Rust" }).await?;
    Post::factory().published().has(Post::tags, &tag).create().await?;

    app.get("/").await.assert_ok().assert_see_html("/tags/rust\"");

    Ok(())
}
