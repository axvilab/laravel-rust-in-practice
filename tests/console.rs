use app::jobs::SendWeeklyDigest;
use app::mail::WeeklyDigest;
use app::models::{Post, Subscriber, User};
use laravel::mail;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn authors_can_be_created_from_the_console(app: Application) -> laravel::Result<()> {
    app.command("authors:create")
        .expects_question("Author name", "Emma")
        .expects_question("Email", "Emma@Example.com")
        .expects_password("Password", "long-password")
        .await
        .assert_successful();

    let user = User::first_where(User::email.eq("emma@example.com")).await?;
    assert!(user.is_some_and(|user| user.name == "Emma"));

    Ok(())
}

#[laravel::test]
async fn the_digest_lists_only_last_weeks_posts(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    Subscriber::factory().count(2).create().await?;
    create!(Post::factory() { title: "Fresh", published_at: laravel::now().minus(2.days()) }).await?;
    create!(Post::factory() { title: "Old", published_at: laravel::now().minus(20.days()) }).await?;

    app.job(SendWeeklyDigest).await.assert_succeeded();

    mail.assert_queued_times::<WeeklyDigest>(2);
    mail.assert_queued_where::<WeeklyDigest>(|email| {
        let html = email.html().unwrap_or_default();
        html.contains("Fresh") && !html.contains("Old")
    });

    Ok(())
}

#[laravel::test]
async fn no_posts_means_no_digest(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    Subscriber::factory().create().await?;

    app.job(SendWeeklyDigest).await.assert_succeeded();

    mail.assert_nothing_sent();

    Ok(())
}

#[laravel::test]
async fn an_existing_email_in_another_case_is_refused(app: Application) -> laravel::Result<()> {
    create!(User::factory() { email: "emma@example.com" }).await?;

    app.command("authors:create")
        .expects_question("Author name", "Emma")
        .expects_question("Email", "Emma@Example.com")
        .expects_password("Password", "long-password")
        .await
        .assert_exit_code(1)
        .assert_error_output_contains("An author with this email already exists.");

    Ok(())
}

#[laravel::test]
async fn the_console_uses_the_same_rules_as_the_forms(app: Application) -> laravel::Result<()> {
    app.command("authors:create")
        .expects_question("Author name", "Emma")
        .expects_question("Email", "emma@")
        .expects_password("Password", "long-password")
        .await
        .assert_exit_code(1)
        .assert_error_output_contains("The email field must be a valid email address.");

    assert!(User::query().count().await? == 0);

    Ok(())
}
