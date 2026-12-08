use app::models::{Post, Tag, User};
use laravel::auth::PersonalAccessToken;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_api_lists_published_posts(app: Application) -> laravel::Result<()> {
    let tag = create!(Tag { name: "Rust" }).await?;
    create!(Post::factory().published() { title: "Visible" }).has(Post::tags, &tag).await?;
    Post::factory().create().await?;

    app.get("/api/posts")
        .await
        .assert_ok()
        .assert_json_path("total", 1)
        .assert_json_path("data.0.title", "Visible")
        .assert_json_path("data.0.tags", json!(["Rust"]))
        .assert_json_missing_path("data.0.body")
        .assert_header_present("x-ratelimit-limit");

    Ok(())
}

#[laravel::test]
async fn creating_needs_a_token(app: Application) {
    app.post("/api/posts")
        .json(json!({ "title": "No token", "body": "..." }))
        .await
        .assert_unauthorized();
}

#[laravel::test]
async fn a_token_creates_a_draft(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let token = PersonalAccessToken::create(&user, "Phone")
        .scopes(["posts:create"])
        .await?;

    app.post("/api/posts")
        .token(token.plain_text())
        .json(json!({ "title": "From the API", "body": "Text" }))
        .await
        .assert_created()
        .assert_json_path("title", "From the API")
        .assert_json_path("published_at", json!(null));

    let post = Post::first_where(Post::title.eq("From the API")).await?.unwrap();
    assert_eq!(post.user_id, Some(user.id));

    Ok(())
}

#[laravel::test]
async fn a_token_without_the_scope_is_forbidden(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let token = PersonalAccessToken::create(&user, "Reader")
        .scopes(["posts:read"])
        .await?;

    app.post("/api/posts")
        .token(token.plain_text())
        .json(json!({ "title": "Nope", "body": "..." }))
        .await
        .assert_forbidden();

    assert_eq!(Post::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn an_expired_token_is_refused(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let token = PersonalAccessToken::create(&user, "Trial")
        .scopes(["posts:create"])
        .expires_in(30.days())
        .await?;

    app.post("/api/posts")
        .token(token.plain_text())
        .json(json!({ "title": "In time", "body": "..." }))
        .await
        .assert_created();

    app.travel(31.days());

    app.post("/api/posts")
        .token(token.plain_text())
        .json(json!({ "title": "Too late", "body": "..." }))
        .await
        .assert_unauthorized();

    Ok(())
}

#[laravel::test]
async fn a_revoked_or_made_up_token_is_refused(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let revoked = PersonalAccessToken::create(&user, "Old phone")
        .scopes(["posts:create"])
        .await?;
    let kept = PersonalAccessToken::create(&user, "New phone")
        .scopes(["posts:create"])
        .await?;

    revoked.token().revoke().await?;

    for token in ["not-a-token", revoked.plain_text()] {
        app.post("/api/posts")
            .token(token)
            .json(json!({ "title": "Nope", "body": "..." }))
            .await
            .assert_unauthorized();
    }

    app.post("/api/posts")
        .token(kept.plain_text())
        .json(json!({ "title": "Yes", "body": "..." }))
        .await
        .assert_created();

    Ok(())
}

#[laravel::test]
async fn invalid_json_gets_422_with_errors(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let token = PersonalAccessToken::create(&user, "Phone").await?;

    app.post("/api/posts")
        .token(token.plain_text())
        .json(json!({ "title": "" }))
        .await
        .assert_status(422)
        .assert_invalid(&["title", "body"]);

    Ok(())
}

#[laravel::test]
async fn the_console_creates_and_revokes_a_token(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.command(&format!("tokens:create {} Phone", user.email))
        .await
        .assert_successful();

    let tokens = PersonalAccessToken::of(&user).await?;
    assert_eq!(tokens.len(), 1);
    assert!(tokens[0].can("posts:create"));
    assert!(!tokens[0].can("posts:delete"));

    app.command(&format!("tokens:revoke {} Phone", user.email))
        .await
        .assert_successful();

    assert!(PersonalAccessToken::of(&user).await?.is_empty());

    Ok(())
}
