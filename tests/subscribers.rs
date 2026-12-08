use app::jobs::NotifySubscribers;
use app::mail::NewPost;
use app::models::{Post, Subscriber, User};
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::{mail, queue};

#[laravel::test]
async fn visitors_can_subscribe(app: Application) -> laravel::Result<()> {
    app.post("/subscribers")
        .form([("email", "Reader@Example.com")])
        .await
        .assert_redirect()
        .assert_session_has("status", "Thanks! New posts will come to your inbox.");

    assert!(Subscriber::first_where(Subscriber::email.eq("reader@example.com")).await?.is_some());

    let duplicate = app.post("/subscribers").form([("email", "reader@example.com")]).await;
    duplicate.assert_invalid_in("subscribe", &["email"]);

    app.get("/")
        .with_cookies_from(&duplicate)
        .await
        .assert_see("This address is already subscribed.");

    Ok(())
}

#[laravel::test]
async fn publishing_a_post_queues_the_notification(app: Application) -> laravel::Result<()> {
    let queue = queue::fake();
    let user = User::factory().create().await?;

    app.post("/admin/posts")
        .acting_as(&user)
        .form([("title", "Fresh post"), ("body", "Text"), ("published", "on")])
        .await
        .assert_redirect();

    let post = Post::first_where(Post::title.eq("Fresh post")).await?.unwrap();

    queue.assert_pushed_where::<NotifySubscribers>(|job| job.post_id == post.id);

    Ok(())
}

#[laravel::test]
async fn saving_a_draft_queues_nothing(app: Application) -> laravel::Result<()> {
    let queue = queue::fake();
    let user = User::factory().create().await?;

    app.post("/admin/posts")
        .acting_as(&user)
        .form([("title", "Draft"), ("body", "Text")])
        .await
        .assert_redirect();

    queue.assert_not_pushed::<NotifySubscribers>();

    Ok(())
}

#[laravel::test]
async fn the_job_emails_every_subscriber(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    Subscriber::factory().count(3).create().await?;
    let post = create!(Post::factory().published() { title: "About traits" }).await?;

    app.job(NotifySubscribers { post_id: post.id }).await.assert_succeeded();

    mail.assert_queued_times::<NewPost>(3);
    mail.assert_queued_where::<NewPost>(|email| email.subject() == "New post: About traits");

    Ok(())
}

#[laravel::test]
async fn a_login_error_stays_in_the_login_form(app: Application) -> laravel::Result<()> {
    let failed = app
        .post("/login")
        .form([("email", "someone@example.com"), ("password", "wrong")])
        .await;

    app.get("/login")
        .with_cookies_from(&failed)
        .await
        .assert_ok()
        .assert_see_html(r#"placeholder="email for new posts" value="""#);

    Ok(())
}
