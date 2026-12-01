use app::models::{Post, Tag, User};
use app::services::ApiTokens;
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
    let mut user = User::factory().create().await?;
    let token = ApiTokens::issue(&mut user).await?;

    app.post("/api/posts")
        .token(&token)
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
async fn invalid_json_gets_422_with_errors(app: Application) -> laravel::Result<()> {
    let mut user = User::factory().create().await?;
    let token = ApiTokens::issue(&mut user).await?;

    app.post("/api/posts")
        .token(&token)
        .json(json!({ "title": "" }))
        .await
        .assert_status(422)
        .assert_invalid(&["title", "body"]);

    Ok(())
}

#[laravel::test]
async fn the_token_command_prints_a_token_once(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.command(&format!("tokens:create {}", user.email))
        .await
        .assert_successful();

    assert!(user.fresh().await?.unwrap().api_token.is_some_and(|hash| hash.len() == 64));

    Ok(())
}

#[laravel::test]
async fn a_wrong_or_replaced_token_is_refused(app: Application) -> laravel::Result<()> {
    let mut user = User::factory().create().await?;
    let old = ApiTokens::issue(&mut user).await?;
    let new = ApiTokens::issue(&mut user).await?;

    for token in ["not-a-token", old.as_str()] {
        app.post("/api/posts")
            .token(token)
            .json(json!({ "title": "Nope", "body": "..." }))
            .await
            .assert_unauthorized();
    }

    app.post("/api/posts")
        .token(&new)
        .json(json!({ "title": "Yes", "body": "..." }))
        .await
        .assert_created();

    Ok(())
}
