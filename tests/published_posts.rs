use app::jobs::NotifySubscribers;
use app::models::{Post, User};
use laravel::queue;
use laravel::testing::prelude::*;

#[laravel::test]
async fn htmx_publishes_a_draft_and_gets_the_row_back(app: Application) -> laravel::Result<()> {
    let queue = queue::fake();
    let user = User::factory().create().await?;
    let post = Post::factory().for_(Post::user, &user).create().await?;

    app.post(&format!("/admin/posts/{}/published", post.slug))
        .acting_as(&user)
        .header("hx-request", "true")
        .await
        .assert_ok()
        .assert_view_is("admin.posts.row")
        .assert_see("Unpublish");

    assert!(post.fresh().await?.unwrap().published_at.is_some());
    queue.assert_pushed::<NotifySubscribers>();

    Ok(())
}

#[laravel::test]
async fn htmx_unpublishes_a_post(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let post = Post::factory().published().for_(Post::user, &user).create().await?;

    app.delete(&format!("/admin/posts/{}/published", post.slug))
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_see("Publish");

    assert!(post.fresh().await?.unwrap().published_at.is_none());

    Ok(())
}
