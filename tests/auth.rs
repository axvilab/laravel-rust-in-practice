use app::models::User;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_are_sent_to_the_login_page(app: Application) {
    app.get("/admin/posts").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn users_can_log_in_and_see_their_posts(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "secret-pass" }).await?;

    let response = app
        .post("/login")
        .form([("email", user.email.as_str()), ("password", "secret-pass")])
        .await;

    response.assert_redirect_to("/admin/posts").assert_authenticated_as(&user);

    app.get("/admin/posts")
        .with_cookies_from(&response)
        .await
        .assert_ok()
        .assert_see("My posts");

    Ok(())
}

#[laravel::test]
async fn a_wrong_password_is_rejected(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "wrong")])
        .await
        .assert_invalid_messages(&[("email", "Wrong email or password.")])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn users_can_log_out(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/logout")
        .acting_as(&user)
        .await
        .assert_redirect_to("/")
        .assert_guest();

    Ok(())
}
