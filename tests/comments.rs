use app::admin::{APPROVE, Comments};
use app::features;
use app::models::{Comment, Post, User};
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::{broadcast, feature};
use laravel_comments::events::{CommentApproved, CommentPosted};
use laravel_comments::{Author, CommentModel, Status};
use navis::testing::PanelTesting;

const GUEST: [(&str, &str); 3] = [("author_name", "Emma"), ("author_email", "emma@example.com"), ("body", "<b>Thanks</b>")];

#[laravel::test]
async fn comments_are_off_by_default(app: Application) -> laravel::Result<()> {
    let post = Post::factory().published().create().await?;

    app.get(&format!("/posts/{}", post.slug)).await.assert_dont_see("Comments");
    app.post(&format!("/posts/{}/comments", post.slug)).form(GUEST).await.assert_status(400);
    app.get(&format!("/posts/{}/comments", post.slug)).await.assert_status(400);

    Ok(())
}

#[laravel::test]
async fn a_guests_comment_waits_for_the_author(app: Application) -> laravel::Result<()> {
    feature::fake(features::comments, true);
    let broadcasts = broadcast::fake();
    let user = User::factory().create().await?;
    let post = create!(Post::factory().published() { user: &user }).await?;
    let threads = format!("/posts/{}/comments", post.slug);

    app.post(&threads)
        .header("hx-request", "true")
        .form(GUEST)
        .await
        .assert_ok()
        .assert_view_is("comments.created")
        .assert_see("once the author has read it")
        .assert_dont_see("<b>Thanks</b>");
    app.get(&threads).await.assert_dont_see("<b>Thanks</b>");
    broadcasts.assert_not_broadcasted::<CommentPosted>();

    let comment = Comment::query().first().await?.unwrap();
    app.panel_as(&user).run(APPROVE, &comment).await;

    app.get(&threads)
        .await
        .assert_see("<b>Thanks</b>")
        .assert_dont_see("emma@example.com");
    broadcasts.assert_broadcasted_where::<CommentApproved>(|event| {
        event.channels == [format!("comments.post.{}", post.id)] && !event.payload.to_string().contains("Thanks")
    });

    Ok(())
}

#[laravel::test]
async fn the_author_answers_at_once(app: Application) -> laravel::Result<()> {
    feature::fake(features::comments, true);
    let user = User::factory().create().await?;
    let post = create!(Post::factory().published() { user: &user }).await?;
    let mut question = Comment::post(post.clone(), Author::guest("Emma", "emma@example.com"), "And lifetimes?").await?;
    question.approve().await?;
    let url = format!("/posts/{}/comments", post.slug);

    app.post(&url)
        .acting_as(&user)
        .form([("body", "Next week"), ("parent_id", &question.id.to_string())])
        .await
        .assert_redirect();

    app.get(&url)
        .await
        .assert_see_in_order(&["And lifetimes?", &user.name, "author", "Next week"]);

    Ok(())
}

#[laravel::test]
async fn a_reply_stays_under_its_own_post(app: Application) -> laravel::Result<()> {
    feature::fake(features::comments, true);
    let user = User::factory().create().await?;
    let post = Post::factory().published().create().await?;
    let other = Post::factory().published().create().await?;
    let comment = Comment::post(other, Author::user(&user), "Elsewhere").await?;

    app.post(&format!("/posts/{}/comments", post.slug))
        .acting_as(&user)
        .form([("body", "Lost"), ("parent_id", &comment.id.to_string())])
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn an_invalid_comment_from_htmx_gets_the_form_back(app: Application) -> laravel::Result<()> {
    feature::fake(features::comments, true);
    let post = Post::factory().published().create().await?;

    app.post(&format!("/posts/{}/comments", post.slug))
        .header("hx-request", "true")
        .form([("author_name", "   "), ("author_email", ""), ("body", "Kept text")])
        .await
        .assert_status(422)
        .assert_header("hx-retarget", "#comment-form")
        .assert_view_is("comments.form")
        .assert_see("What's your name?")
        .assert_see("Where can the author answer you?")
        .assert_see_html(">Kept text</textarea>")
        .assert_dont_see("<html");

    assert_eq!(Comment::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn deleting_a_post_takes_its_comments_along(_app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let post = Post::factory().published().create().await?;
    let other = Post::factory().published().create().await?;
    Comment::post(post.clone(), Author::user(&user), "Gone").await?;
    Comment::post(other, Author::user(&user), "Stays").await?;

    post.delete().await?;

    assert_eq!(Comment::query().pluck(Comment::body).await?, ["Stays"]);

    Ok(())
}

#[laravel::test]
async fn the_panel_shows_what_waits(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let post = create!(Post::factory().published() { user: &user }).await?;
    let waiting = Comment::post(post.clone(), Author::guest("Emma", "emma@example.com"), "Hi").await?;
    let shown = Comment::post(post, Author::user(&user), "Hello").await?;

    app.panel_as(&user)
        .list::<Comments>()
        .tab("Waiting")
        .await
        .assert_shows([&waiting])
        .assert_missing([&shown]);
    assert_eq!(waiting.status, Status::Pending);

    Ok(())
}

#[laravel::test]
async fn comments_are_rate_limited(app: Application) -> laravel::Result<()> {
    feature::fake(features::comments, true);
    let post = Post::factory().published().create().await?;
    let url = format!("/posts/{}/comments", post.slug);

    for _ in 0..10 {
        app.post(&url).form(GUEST).await.assert_redirect();
    }

    app.post(&url).form(GUEST).await.assert_status(429);

    Ok(())
}

#[laravel::test]
async fn comments_enable_command_turns_them_on(app: Application) -> laravel::Result<()> {
    app.command("comments:enable").await.assert_successful();

    assert!(feature::active(features::comments).await?);

    Ok(())
}
