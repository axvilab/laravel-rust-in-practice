use laravel::console::{Console, command};

use crate::models::User;
use crate::services::ApiTokens;

/// Issue a new API token for an author. The old one stops working.
#[command("tokens:create")]
pub async fn create_token(
    /// The author's email.
    email: String,
    console: &mut Console,
) -> laravel::Result<u8> {
    let Some(mut user) = User::first_where(User::email.eq(email.to_lowercase())).await? else {
        console.error(format!("There's no author {email}."));
        return Ok(1);
    };

    let token = ApiTokens::issue(&mut user).await?;

    console.line(&token);
    console.note("Save the token", "It is shown once: the database keeps only its hash.");

    Ok(0)
}
