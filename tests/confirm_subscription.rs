use app::http::handlers::subscriptions;
use app::mail::ConfirmSubscriptionMail;
use app::models::Subscriber;
use app::workflows::{ConfirmSubscription, confirmation};
use laravel::testing::prelude::*;
use laravel::{mail, url};

#[laravel::test]
async fn confirming_marks_the_subscriber(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let subscriber = Subscriber::factory().unconfirmed().create().await?;

    let run = app.workflow(ConfirmSubscription { subscriber_id: subscriber.id }).await;

    mail.assert_sent::<ConfirmSubscriptionMail>();
    run.assert_waiting_for(confirmation(subscriber.id));

    run.resume(confirmation(subscriber.id), true)
        .await
        .assert_step_ran("mark as confirmed")
        .assert_completed();

    assert!(subscriber.fresh().await?.unwrap().confirmed_at.is_some());

    Ok(())
}

#[laravel::test]
async fn silence_for_three_days_forgets_the_address(app: Application) -> laravel::Result<()> {
    let _mail = mail::fake();
    let subscriber = Subscriber::factory().unconfirmed().create().await?;

    let run = app.workflow(ConfirmSubscription { subscriber_id: subscriber.id }).await;

    app.travel(4.days());
    run.advance().await.assert_step_ran("forget the address").assert_completed();

    app.assert_model_missing(&subscriber).await;

    Ok(())
}

#[laravel::test]
async fn the_link_needs_a_valid_signature(app: Application) -> laravel::Result<()> {
    let subscriber = Subscriber::factory().unconfirmed().create().await?;

    app.get(&format!("/subscriptions/{}", subscriber.id)).await.assert_forbidden();

    let signed = url::temporary_signed_route(subscriptions::show, 3.days(), &subscriber)?;

    app.get(&signed)
        .await
        .assert_ok()
        .assert_see("Yes, confirm");

    Ok(())
}

#[laravel::test]
async fn pressing_the_button_resumes_the_workflow(app: Application) -> laravel::Result<()> {
    let _mail = mail::fake();
    let subscriber = Subscriber::factory().unconfirmed().create().await?;
    app.workflow(ConfirmSubscription { subscriber_id: subscriber.id }).await;

    let signed = url::temporary_signed_route(subscriptions::show, 3.days(), &subscriber)?;

    app.post(&signed).await.assert_ok().assert_see("Done!");

    assert!(subscriber.fresh().await?.unwrap().confirmed_at.is_some());

    app.post(&signed).await.assert_ok().assert_see("This link no longer works");

    Ok(())
}
