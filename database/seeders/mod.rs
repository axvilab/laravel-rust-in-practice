use laravel::db::seeder;
use laravel::model::create;

use crate::models::{Post, Tag, User};

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    let author = create!(User::factory() {
        name: "Test User",
        email: "test@example.com",
    })
    .await?;

    let tags = create!([Tag { name: "Rust" }, Tag { name: "Laravel" }, Tag { name: "SQL" }]).await?;

    Post::factory()
        .published()
        .count(12)
        .for_(Post::user, &author)
        .has(Post::tags, &tags[..2])
        .create()
        .await?;
    Post::factory().count(3).for_(Post::user, &author).create().await?;

    Ok(())
}
