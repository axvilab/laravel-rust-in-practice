use app::models::{Post, User};
use laravel::auth::PersonalAccessToken;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_crossposted_article_needs_its_source(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/admin/posts")
        .acting_as(&user)
        .from("/admin/posts/create")
        .form([("title", "Twice"), ("body", "Text"), ("crossposted", "on"), ("source_name", ""), ("source_url", "")])
        .await
        .assert_redirect_back_with_errors(&["source_name", "source_url"])
        .assert_session_has_input("title", "Twice");

    app.post("/admin/posts")
        .acting_as(&user)
        .form([("title", "Twice"), ("body", "Text"), ("source_name", ""), ("source_url", "")])
        .await
        .assert_redirect_to("/admin/posts");

    Ok(())
}

#[laravel::test]
async fn the_original_is_the_canonical_page(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let form = [
        ("title", "Twice"),
        ("body", "Text"),
        ("published", "on"),
        ("source_name", "DEV"),
        ("source_url", "https://dev.to/me/twice"),
    ];

    app.post("/admin/posts")
        .acting_as(&user)
        .form(form.into_iter().chain([("crossposted", "on")]).collect::<Vec<_>>())
        .await
        .assert_redirect_to("/admin/posts");

    app.get("/posts/twice")
        .await
        .assert_see("First published on")
        .assert_see_html("<link rel=\"canonical\" href=\"https://dev.to/me/twice\"");

    // The box is unticked, but the browser still sends what the fields hold...
    app.put("/admin/posts/twice")
        .acting_as(&user)
        .form(form)
        .await
        .assert_redirect_to("/admin/posts");

    let post = Post::first_where(Post::slug.eq("twice")).await?.unwrap();
    assert_eq!((post.source_name, post.source_url), (None, None));

    Ok(())
}

#[laravel::test]
async fn the_tag_list_has_limits(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    for (tags, message) in [
        ("a, b, c, d, e, f", "Too many tags: 6, and 5 is the limit."),
        ("rust, a-tag-nobody-will-ever-search-for", "The tag \"a-tag-nobody-will-ever-search-for\" is too long."),
    ] {
        app.post("/admin/posts")
            .acting_as(&user)
            .form([("title", "Tagged"), ("body", "Text"), ("tags", tags)])
            .await
            .assert_invalid_messages(&[("tags", message)]);
    }

    Ok(())
}

#[laravel::test]
async fn a_draft_title_is_checked_before_the_form_is_sent(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    create!(Post::factory() { user: &user, title: "Taken" }).await?;
    create!(Post::factory() { title: "Someone else's" }).await?;

    app.post("/admin/drafts")
        .acting_as(&user)
        .precognitive()
        .header("Precognition-Validate-Only", "title")
        .json(json!({ "title": "Taken", "body": "" }))
        .await
        .assert_status(422)
        .assert_invalid_messages(&[("title", "You already have a post with this title.")])
        .assert_valid(&["body"]);

    app.post("/admin/drafts")
        .acting_as(&user)
        .precognitive()
        .header("Precognition-Validate-Only", "title")
        .json(json!({ "title": "Someone else's", "body": "" }))
        .await
        .assert_successful_precognition();

    assert_eq!(Post::query().count().await?, 2);

    Ok(())
}

#[laravel::test]
async fn the_api_names_the_item_that_failed(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let token = PersonalAccessToken::create(&user, "Phone").await?;

    app.post("/api/posts")
        .token(token.plain_text())
        .json(json!({
            "title": "Nested",
            "body": "Text",
            "tags": ["rust", ""],
            "source": { "name": "DEV", "url": "http://dev.to" },
        }))
        .await
        .assert_status(422)
        .assert_invalid(&["tags.1", "source.url"])
        .assert_valid(&["tags.0", "source.name"]);

    app.post("/api/posts")
        .token(token.plain_text())
        .json(json!({
            "title": "Nested",
            "body": "Text",
            "tags": ["Rust", "Laravel"],
            "source": { "name": "DEV", "url": "https://dev.to/me/nested" },
        }))
        .await
        .assert_created()
        .assert_json_path("tags", json!(["Rust", "Laravel"]));

    Ok(())
}
