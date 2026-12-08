use app::models::{Post, User};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn an_author_can_publish_a_post_with_tags(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/admin/posts")
        .acting_as(&user)
        .form([
            ("title", "My first post"),
            ("body", "Text"),
            ("tags", "Rust, laravel, rust"),
            ("published", "on"),
        ])
        .await
        .assert_redirect_to("/admin/posts")
        .assert_session_has("status", "Post created.");

    let mut post = Post::first_where(Post::title.eq("My first post")).await?.unwrap();
    post.load(Post::tags).await?;

    assert_eq!(post.user_id, Some(user.id));
    assert!(post.published_at.is_some());
    assert_eq!(post.tags.len(), 2);

    Ok(())
}

#[laravel::test]
async fn a_post_may_have_no_tags(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    // A browser sends every text field of the form, the empty ones too...
    app.post("/admin/posts")
        .acting_as(&user)
        .form([("title", "No tags"), ("excerpt", ""), ("body", "Text"), ("tags", "")])
        .await
        .assert_redirect_to("/admin/posts");

    assert_eq!(Post::query().count().await?, 1);

    Ok(())
}

#[laravel::test]
async fn the_title_is_required(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/admin/posts")
        .acting_as(&user)
        .form([("title", ""), ("body", "Text")])
        .await
        .assert_invalid_messages(&[("title", "Give the post a title.")]);

    assert_eq!(Post::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn unchecking_published_turns_a_post_into_a_draft(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let post = Post::factory().published().for_(Post::user, &user).create().await?;

    app.put(&format!("/admin/posts/{}", post.slug))
        .acting_as(&user)
        .form([("title", "New title"), ("body", "New text")])
        .await
        .assert_redirect_to("/admin/posts");

    let post = post.fresh().await?.unwrap();
    assert_eq!(post.title, "New title");
    assert!(post.published_at.is_none());

    Ok(())
}

#[laravel::test]
async fn strangers_cannot_touch_someone_elses_post(app: Application) -> laravel::Result<()> {
    let author = User::factory().create().await?;
    let stranger = User::factory().create().await?;
    let post = create!(Post::factory() { user: &author }).await?;

    app.get(&format!("/admin/posts/{}/edit", post.slug))
        .acting_as(&stranger)
        .await
        .assert_not_found();

    app.delete(&format!("/admin/posts/{}", post.slug))
        .acting_as(&stranger)
        .await
        .assert_not_found();

    app.assert_model_exists(&post).await;

    Ok(())
}

#[laravel::test]
async fn an_empty_excerpt_is_stored_as_null(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/admin/posts")
        .acting_as(&user)
        .form([("title", "No excerpt"), ("excerpt", ""), ("body", "Text")])
        .await
        .assert_redirect();

    let post = Post::first_where(Post::title.eq("No excerpt")).await?.unwrap();
    assert_eq!(post.excerpt, None);

    Ok(())
}

#[laravel::test]
async fn the_forms_render(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let post = Post::factory().for_(Post::user, &user).create().await?;

    app.get("/admin/posts/create")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_see("New post");

    app.get(&format!("/admin/posts/{}/edit", post.slug))
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_see(&post.title);

    Ok(())
}

#[laravel::test]
async fn the_admin_list_links_by_slug(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    create!(Post::factory() { user: &user, title: "Hello, Rust!" }).await?;

    app.get("/admin/posts")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_see_html("/admin/posts/hello-rust/edit\"");

    Ok(())
}

#[laravel::test]
async fn admin_redirects_to_the_post_list(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/admin").acting_as(&user).await.assert_redirect_to("/admin/posts");

    Ok(())
}
