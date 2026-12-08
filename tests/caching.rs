use app::models::{Post, Tag, User};
use app::support::blog_cache;
use laravel::cache;
use laravel::model::{create, update};
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_tag_cloud_counts_published_posts(_app: Application) -> laravel::Result<()> {
    let rust = create!(Tag { name: "Rust" }).await?;
    Post::factory().published().count(2).has(Post::tags, &rust).create().await?;
    Post::factory().has(Post::tags, &rust).create().await?;
    create!(Tag { name: "Empty" }).await?;

    let cloud = blog_cache::tag_cloud().await?;

    assert_eq!(cloud.len(), 1);
    assert_eq!(cloud[0].posts_count, 2);

    Ok(())
}

#[laravel::test]
async fn saving_a_post_forgets_the_cached_cloud(_app: Application) -> laravel::Result<()> {
    blog_cache::tag_cloud().await?;
    assert!(cache::has(blog_cache::TAG_CLOUD).await?);

    let mut post = Post::factory().create().await?;
    assert!(!cache::has(blog_cache::TAG_CLOUD).await?);

    blog_cache::tag_cloud().await?;
    update!(post { title: "Another title" }).await?;
    assert!(!cache::has(blog_cache::TAG_CLOUD).await?);

    Ok(())
}

#[laravel::test]
async fn changing_only_tags_forgets_the_feed(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let post = create!(Post::factory().published() { user: &user, title: "Unchanged", body: "Text" }).await?;

    app.get("/feed.xml").await.assert_ok();
    assert!(cache::has(blog_cache::RSS).await?);

    app.put(&format!("/admin/posts/{}", post.slug))
        .acting_as(&user)
        .form([("title", "Unchanged"), ("body", "Text"), ("published", "on"), ("tags", "Fresh")])
        .await
        .assert_redirect();

    assert!(!cache::has(blog_cache::RSS).await?);

    Ok(())
}
