use app::models::Post;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn search_finds_published_posts_only(app: Application) -> laravel::Result<()> {
    create!(Post::factory().published() { title: "Traits without pain", body: "..." }).await?;
    create!(Post::factory() { title: "Traits in a draft", body: "..." }).await?;
    create!(Post::factory().published() { title: "About SQL", body: "..." }).await?;

    app.get("/search?q=Traits")
        .await
        .assert_ok()
        .assert_see("Traits without pain")
        .assert_dont_see("Traits in a draft")
        .assert_dont_see("About SQL");

    Ok(())
}

#[laravel::test]
async fn htmx_gets_only_the_results_fragment(app: Application) -> laravel::Result<()> {
    create!(Post::factory().published() { title: "Closures", body: "..." }).await?;

    app.get("/search?q=Closures")
        .header("hx-request", "true")
        .await
        .assert_ok()
        .assert_fragment_is("results")
        .assert_see("Closures")
        .assert_dont_see("<html");

    Ok(())
}

#[laravel::test]
async fn an_empty_query_shows_just_the_form(app: Application) {
    app.get("/search").await.assert_ok().assert_view_has("posts", serde_json::Value::Null);
}

#[laravel::test]
async fn search_ignores_case_in_any_alphabet(app: Application) -> laravel::Result<()> {
    create!(Post::factory().published() { title: "Rust і Трейти", body: "..." }).await?;

    app.get("/search?q=rust").await.assert_see("Rust і Трейти");
    app.get("/search?q=трейти").await.assert_see("Rust і Трейти");

    Ok(())
}

#[laravel::test]
async fn history_restore_gets_the_whole_page(app: Application) -> laravel::Result<()> {
    create!(Post::factory().published() { title: "Closures", body: "..." }).await?;

    app.get("/search?q=Closures")
        .header("hx-request", "true")
        .header("hx-history-restore-request", "true")
        .await
        .assert_ok()
        .assert_see_html("<html")
        .assert_see("Closures");

    Ok(())
}

#[laravel::test]
async fn search_responses_vary_on_htmx(app: Application) {
    app.get("/search?q=anything").await.assert_header("vary", "HX-Request");
}
