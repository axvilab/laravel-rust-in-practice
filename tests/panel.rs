use app::admin::{Comments, PUBLISH, Posts, StorePost, StoreTag, Tags};
use app::jobs::NotifySubscribers;
use app::models::{Comment, Post, Tag, User};
use laravel::model::create;
use laravel::queue;
use laravel::testing::prelude::*;
use laravel_comments::{Author, CommentModel};
use navis::testing::PanelTesting;

#[laravel::test]
async fn an_author_writes_a_post_in_the_panel(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let tag = create!(Tag { name: "Rust" }).await?;
    let panel = app.panel_as(&user);

    panel.create::<Posts>().fill(StorePost::title, "").await.assert_invalid(&["title", "body"]);
    panel
        .create::<Posts>()
        .fill(StorePost::title, "From the panel")
        .fill(StorePost::body, "Text")
        .fill(StorePost::tags, vec![tag.id])
        .await
        .assert_saved();

    let mut post = Post::first_where(Post::title.eq("From the panel")).await?.unwrap();
    post.load(Post::tags).await?;

    assert_eq!(post.user_id, Some(user.id));
    assert_eq!(post.slug, "from-the-panel");
    assert_eq!(post.tags.len(), 1);

    Ok(())
}

#[laravel::test]
async fn publishing_tells_the_subscribers_once(app: Application) -> laravel::Result<()> {
    let queue = queue::fake();
    let user = User::factory().create().await?;
    let post = create!(Post::factory() { user: &user }).await?;

    app.panel_as(&user).run(PUBLISH, &post).await;

    assert!(post.fresh().await?.unwrap().published_at.is_some());
    queue.assert_pushed::<NotifySubscribers>();

    Ok(())
}

#[laravel::test]
async fn an_author_sees_only_their_own(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let mine = create!(Post::factory().published() { user: &user }).await?;
    let other = Post::factory().published().create().await?;
    let comment = Comment::post(mine.clone(), Author::user(&user), "Mine").await?;
    let elsewhere = Comment::post(other.clone(), Author::user(&user), "Elsewhere").await?;
    let panel = app.panel_as(&user);

    panel.list::<Posts>().await.assert_shows([&mine]).assert_missing([&other]);
    panel.list::<Comments>().await.assert_shows([&comment]).assert_missing([&elsewhere]);
    panel.edit::<Posts>(&other).await.assert_not_found();

    Ok(())
}

#[laravel::test]
async fn a_tag_keeps_the_limit_of_the_form(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.panel_as(&user)
        .create::<Tags>()
        .fill(StoreTag::name, "a-tag-nobody-will-ever-search-for")
        .await
        .assert_invalid(&["name"]);

    Ok(())
}

#[laravel::test]
async fn a_renamed_tag_reaches_the_cached_front_page(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let tag = create!(Tag { name: "Rust" }).await?;
    create!(Post::factory().published() { user: &user }).has(Post::tags, &tag).await?;
    app.get("/").await.assert_see("#Rust");

    app.panel_as(&user)
        .edit::<Tags>(&tag)
        .fill(StoreTag::name, "Ferris")
        .await
        .assert_saved();

    app.get("/").await.assert_see("#Ferris").assert_dont_see("#Rust");

    Ok(())
}

#[laravel::test]
async fn guests_are_sent_to_the_panels_sign_in(app: Application) {
    app.get("/panel").await.assert_redirect();
}
