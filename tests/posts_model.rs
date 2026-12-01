use app::models::Post;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_slug_is_made_from_the_title(_app: Application) -> laravel::Result<()> {
    let post = create!(Post { title: "Hello, Rust!", body: "..." }).await?;

    assert_eq!(post.slug, "hello-rust");

    Ok(())
}

#[laravel::test]
async fn a_repeated_title_gets_a_numbered_slug(_app: Application) -> laravel::Result<()> {
    create!(Post { title: "Hello, Rust!", body: "..." }).await?;
    let second = create!(Post { title: "Hello, Rust!", body: "..." }).await?;
    let third = create!(Post { title: "Hello, Rust!", body: "..." }).await?;

    assert_eq!(second.slug, "hello-rust-2");
    assert_eq!(third.slug, "hello-rust-3");

    Ok(())
}

#[laravel::test]
async fn drafts_and_future_posts_are_not_published(_app: Application) -> laravel::Result<()> {
    Post::factory().published().count(2).create().await?;
    Post::factory().create().await?;
    create!(Post::factory() { published_at: laravel::now().plus(1.day()) }).await?;

    let published = Post::query().filter(Post::is_published()).count().await?;

    assert_eq!(published, 2);

    Ok(())
}

#[test]
fn ukrainian_letters_follow_ukrainian_rules() {
    assert_eq!(app::support::slug("Щасливий їжак"), "shhaslyvyj-yizhak");
}
