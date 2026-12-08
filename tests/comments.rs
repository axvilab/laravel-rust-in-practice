use app::events::CommentPosted;
use app::features;
use app::models::{Comment, Post};
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::{broadcast, feature};

#[laravel::test]
async fn comments_are_off_by_default(app: Application) -> laravel::Result<()> {
    let post = Post::factory().published().create().await?;

    app.get(&format!("/posts/{}", post.slug)).await.assert_dont_see("Comments");

    app.post(&format!("/posts/{}/comments", post.slug))
        .form([("author_name", "Guest"), ("body", "Hello")])
        .await
        .assert_status(400);

    Ok(())
}

#[laravel::test]
async fn a_comment_is_saved_and_broadcast(app: Application) -> laravel::Result<()> {
    feature::fake(features::comments, true);
    let broadcasts = broadcast::fake();
    let post = Post::factory().published().create().await?;

    app.post(&format!("/posts/{}/comments", post.slug))
        .header("hx-request", "true")
        .form([("author_name", "Guest"), ("body", "<b>Thanks</b>")])
        .await
        .assert_ok()
        .assert_view_is("comments.created")
        .assert_see("<b>Thanks</b>");

    let comment = Comment::first_where(Comment::post_id.eq(post.id)).await?.unwrap();

    broadcasts.assert_broadcasted_where::<CommentPosted>(|event| {
        event.channels == [format!("posts.{}", post.id)]
            && event.payload["comment_id"] == comment.id
            && event.payload["html"].as_str().is_some_and(|html| html.contains("&lt;b&gt;"))
    });

    Ok(())
}

#[laravel::test]
async fn the_post_page_lists_comments_in_order(app: Application) -> laravel::Result<()> {
    feature::fake(features::comments, true);
    let post = Post::factory().published().create().await?;
    create!(Comment { post: &post, author_name: "First", body: "1" }).await?;
    create!(Comment { post: &post, author_name: "Second", body: "2" }).await?;

    app.get(&format!("/posts/{}", post.slug))
        .await
        .assert_ok()
        .assert_see_in_order(&["First", "Second"]);

    Ok(())
}

#[laravel::test]
async fn comments_enable_command_turns_them_on(app: Application) -> laravel::Result<()> {
    app.command("comments:enable").await.assert_successful();

    assert!(feature::active(features::comments).await?);

    Ok(())
}

#[laravel::test]
async fn an_invalid_comment_from_htmx_gets_the_form_back(app: Application) -> laravel::Result<()> {
    feature::fake(features::comments, true);
    let post = Post::factory().published().create().await?;

    app.post(&format!("/posts/{}/comments", post.slug))
        .header("hx-request", "true")
        .form([("author_name", "   "), ("body", "Kept text")])
        .await
        .assert_status(422)
        .assert_header("hx-retarget", "#comment-form")
        .assert_view_is("comments.form")
        .assert_see("What's your name?")
        .assert_see_html(">Kept text</textarea>")
        .assert_dont_see("<html");

    assert_eq!(Comment::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn comments_are_rate_limited(app: Application) -> laravel::Result<()> {
    feature::fake(features::comments, true);
    let post = Post::factory().published().create().await?;
    let url = format!("/posts/{}/comments", post.slug);

    for _ in 0..10 {
        app.post(&url).form([("author_name", "Guest"), ("body", "Hi")]).await.assert_redirect();
    }

    app.post(&url).form([("author_name", "Guest"), ("body", "Hi")]).await.assert_status(429);

    Ok(())
}

#[laravel::test]
async fn htmx_gets_the_comment_and_a_fresh_form(app: Application) -> laravel::Result<()> {
    feature::fake(features::comments, true);
    let post = Post::factory().published().create().await?;

    app.post(&format!("/posts/{}/comments", post.slug))
        .header("hx-request", "true")
        .form([("author_name", "Guest"), ("body", "Thanks")])
        .await
        .assert_ok()
        .assert_see_in_order(&["Thanks", "hx-swap-oob"]);

    Ok(())
}
