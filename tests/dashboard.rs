use app::models::{Comment, Post, Subscriber, User};
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel_comments::{Author, CommentModel};

#[laravel::test]
async fn the_dashboard_counts_the_authors_posts(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    Post::factory().published().count(2).for_(Post::user, &user).create().await?;
    Post::factory().for_(Post::user, &user).create().await?;
    Post::factory().published().create().await?;
    Subscriber::factory().count(3).create().await?;
    Subscriber::factory().unconfirmed().create().await?;
    let own = Post::factory().published().for_(Post::user, &user).create().await?;
    let other = Post::factory().published().create().await?;
    Comment::post(own, Author::user(&user), "Mine").await?;
    Comment::post(other, Author::user(&user), "Elsewhere").await?;

    app.get("/admin/dashboard")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("Admin/Dashboard")
        .equals("stats.published", 3)
        .equals("stats.drafts", 1)
        .equals("stats.subscribers", 3)
        .equals("stats.comments_this_week", 1)
        .missing("recent_comments")
        .deferred("default", &["recent_comments"]);

    Ok(())
}

#[laravel::test]
async fn recent_comments_load_on_the_follow_up_request(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let post = create!(Post::factory().published() { user: &user, title: "My post" }).await?;
    let other = Post::factory().published().create().await?;
    Comment::post(post, Author::user(&user), "Great").await?;
    Comment::post(other, Author::user(&user), "Elsewhere").await?;

    let page = app.get("/admin/dashboard").acting_as(&user).await.assert_inertia();

    page.load_deferred_props()
        .await
        .has_count("recent_comments", 1)
        .equals("recent_comments.0.post_title", "My post");

    Ok(())
}

#[laravel::test]
async fn a_quick_draft_needs_a_title(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/admin/drafts")
        .acting_as(&user)
        .header("x-inertia", "true")
        .json(json!({ "title": "", "body": "An idea" }))
        .await
        .assert_invalid_messages(&[("title", "Give the draft a title.")]);

    app.post("/admin/drafts")
        .acting_as(&user)
        .header("x-inertia", "true")
        .json(json!({ "title": "An idea for later", "body": "An idea" }))
        .await
        .assert_redirect();

    let draft = Post::first_where(Post::title.eq("An idea for later")).await?.unwrap();
    assert!(draft.published_at.is_none());

    Ok(())
}

#[laravel::test]
async fn the_dashboard_title_comes_from_the_server(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/admin/dashboard")
        .acting_as(&user)
        .await
        .assert_head()
        .title("Dashboard · Rust Notes")
        .has("robots");

    Ok(())
}
