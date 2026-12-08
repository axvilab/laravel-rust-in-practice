use app::models::{Post, User};
use laravel::http::client::Attachment;
use laravel::storage;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_cover_is_stored_on_the_public_disk(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("public")?;
    let user = User::factory().create().await?;

    app.post("/admin/posts")
        .acting_as(&user)
        .attach("cover", Attachment::from_path("tests/fixtures/cover.png"))
        .form([("title", "With a cover"), ("body", "Text")])
        .await
        .assert_redirect_to("/admin/posts");

    let post = Post::first_where(Post::title.eq("With a cover")).await?.unwrap();
    let path = post.cover_path.clone().expect("a cover path");

    assert!(path.starts_with("covers/"));
    disk.assert_exists(&path).await;

    Ok(())
}

#[laravel::test]
async fn a_text_file_is_not_an_image(app: Application) -> laravel::Result<()> {
    storage::fake("public")?;
    let user = User::factory().create().await?;

    app.post("/admin/posts")
        .acting_as(&user)
        .attach("cover", Attachment::from_path("tests/fixtures/not-an-image.png"))
        .form([("title", "Sneaky file"), ("body", "Text")])
        .await
        .assert_invalid(&["cover"]);

    Ok(())
}

#[laravel::test]
async fn deleting_a_post_deletes_its_cover(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("public")?;
    let user = User::factory().create().await?;

    app.post("/admin/posts")
        .acting_as(&user)
        .attach("cover", Attachment::from_path("tests/fixtures/cover.png"))
        .form([("title", "Temporary"), ("body", "Text")])
        .await;

    let post = Post::first_where(Post::title.eq("Temporary")).await?.unwrap();
    let path = post.cover_path.clone().unwrap();

    app.delete(&format!("/admin/posts/{}", post.slug))
        .acting_as(&user)
        .await
        .assert_redirect_to("/admin/posts");

    disk.assert_missing(&path).await;

    Ok(())
}

#[laravel::test]
async fn replacing_a_cover_deletes_the_old_file(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("public")?;
    let user = User::factory().create().await?;

    app.post("/admin/posts")
        .acting_as(&user)
        .attach("cover", Attachment::from_path("tests/fixtures/cover.png"))
        .form([("title", "Replaceable"), ("body", "Text")])
        .await;

    let post = Post::first_where(Post::title.eq("Replaceable")).await?.unwrap();
    let old = post.cover_path.clone().unwrap();

    app.put(&format!("/admin/posts/{}", post.slug))
        .acting_as(&user)
        .attach("cover", Attachment::from_path("tests/fixtures/cover.png"))
        .form([("title", "Replaceable"), ("body", "Text")])
        .await
        .assert_redirect_to("/admin/posts");

    let new = post.fresh().await?.unwrap().cover_path.unwrap();

    assert_ne!(old, new);
    disk.assert_missing(&old).await;
    disk.assert_exists(&new).await;

    Ok(())
}
