use laravel::console::{Console, command};

use crate::jobs::SendWeeklyDigest;

/// Send the weekly digest right now, without waiting for Monday.
#[command("digest:send")]
pub async fn send_digest(console: &mut Console) -> laravel::Result<()> {
    SendWeeklyDigest.dispatch().await?;

    console.success("The digest is queued.");

    Ok(())
}
