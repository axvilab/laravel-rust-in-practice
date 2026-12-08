use app::models::{Post, User};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_post_page_has_social_tags_and_structured_data(app: Application) -> laravel::Result<()> {
    let author = create!(User::factory() { name: "Emma" }).await?;
    let post = create!(Post::factory().published() {
        user: &author,
        title: "Ownership and Borrowing",
        excerpt: "Ownership in a nutshell.",
    })
    .await?;

    app.get(&format!("/posts/{}", post.slug))
        .await
        .assert_head()
        .title("Ownership and Borrowing · Rust Notes")
        .meta("description", "Ownership in a nutshell.")
        .meta("og:type", "article")
        .schema("BlogPosting")
        .missing("robots");

    Ok(())
}

#[laravel::test]
async fn admin_pages_are_hidden_from_robots(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/admin/posts").acting_as(&user).await.assert_head().has("robots");

    Ok(())
}

#[laravel::test]
async fn admin_pages_have_their_own_titles(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/admin/posts").acting_as(&user).await.assert_head().title("My posts · Rust Notes");
    app.get("/admin/posts/create").acting_as(&user).await.assert_head().title("New post · Rust Notes");

    Ok(())
}

#[laravel::test]
async fn every_page_of_the_list_is_its_own_canonical(app: Application) -> laravel::Result<()> {
    Post::factory().published().count(12).create().await?;

    app.get("/?page=2&utm_source=news")
        .await
        .assert_head()
        .link("canonical", "http://localhost:8000?page=2");

    Ok(())
}
