use app::models::Post;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_home_page_lists_only_published_posts(app: Application) -> laravel::Result<()> {
    create!(Post::factory().published() { title: "Visible to everyone" }).await?;
    create!(Post::factory() { title: "Draft" }).await?;

    app.get("/")
        .await
        .assert_ok()
        .assert_see("Visible to everyone")
        .assert_dont_see("Draft");

    Ok(())
}

#[laravel::test]
async fn a_post_renders_markdown_and_escapes_html(app: Application) -> laravel::Result<()> {
    let post = create!(Post::factory().published() {
        body: "**bold** <script>alert(1)</script>",
    })
    .await?;

    app.get(&format!("/posts/{}", post.slug))
        .await
        .assert_ok()
        .assert_see_html("<strong>bold</strong>")
        .assert_dont_see_html("<script>");

    Ok(())
}

#[laravel::test]
async fn drafts_are_not_found(app: Application) -> laravel::Result<()> {
    let draft = Post::factory().create().await?;

    app.get(&format!("/posts/{}", draft.slug))
        .await
        .assert_not_found()
        .assert_see("isn't published yet");

    Ok(())
}

#[laravel::test]
async fn the_list_is_paginated(app: Application) -> laravel::Result<()> {
    Post::factory().published().count(12).create().await?;

    app.get("/?page=2").await.assert_ok().assert_view_where(
        "posts.data",
        |posts: Vec<serde_json::Value>| posts.len() == 2,
    );

    Ok(())
}

#[laravel::test]
async fn post_links_use_the_slug(app: Application) -> laravel::Result<()> {
    create!(Post::factory().published() { title: "Hello, Rust!" }).await?;

    app.get("/").await.assert_ok().assert_see_html("/posts/hello-rust\"");

    Ok(())
}
