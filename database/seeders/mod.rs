use laravel::db::seeder;
use laravel::model::create;

use crate::models::{Post, User};

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    create!(User::factory() {
        name: "Test User",
        email: "test@example.com",
    })
    .await?;

    Post::factory().published().count(12).create().await?;
    Post::factory().count(3).create().await?;

    Ok(())
}
