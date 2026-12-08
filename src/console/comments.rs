use laravel::console::{Console, command};
use laravel::feature;

use crate::features;

/// Turn comments on for every visitor.
#[command("comments:enable")]
pub async fn enable(console: &mut Console) -> laravel::Result<()> {
    feature::activate(features::comments).await?;
    console.success("Comments are on.");

    Ok(())
}

/// Turn comments off again.
#[command("comments:disable")]
pub async fn disable(console: &mut Console) -> laravel::Result<()> {
    feature::deactivate(features::comments).await?;
    console.success("Comments are off.");

    Ok(())
}
