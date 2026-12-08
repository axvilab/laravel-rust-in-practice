use laravel::db::seeder;
use laravel::model::create;

use crate::models::{Post, Tag, User};

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    create!(User::factory() {
        name: "Test User",
        email: "test@example.com",
    })
    .await?;

    let tags = create!([Tag { name: "Rust" }, Tag { name: "Laravel" }, Tag { name: "SQL" }]).await?;

    Post::factory()
        .published()
        .count(12)
        .has(Post::tags, &tags[..2])
        .create()
        .await?;
    Post::factory().count(3).create().await?;

    Ok(())
}
