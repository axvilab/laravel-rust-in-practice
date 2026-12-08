use laravel::auth::PersonalAccessToken;
use laravel::console::{Console, command};

use crate::models::User;

/// Issue an API token that can create posts.
#[command("tokens:create")]
pub async fn create_token(
    /// The author's email.
    email: String,
    /// What the token is for, such as "Phone".
    name: String,
    console: &mut Console,
) -> laravel::Result<u8> {
    let Some(user) = User::first_where(User::email.eq(email.to_lowercase())).await? else {
        console.error(format!("There's no author {email}."));
        return Ok(1);
    };

    let token = PersonalAccessToken::create(&user, name)
        .scopes(["posts:create"])
        .await?;

    console.line(token.plain_text());
    console.note("Save the token", "It is shown once: the database keeps only its hash.");

    Ok(0)
}

/// Revoke an author's API tokens with this name.
#[command("tokens:revoke")]
pub async fn revoke_token(
    /// The author's email.
    email: String,
    /// The name the token was created with.
    name: String,
    console: &mut Console,
) -> laravel::Result<u8> {
    let Some(user) = User::first_where(User::email.eq(email.to_lowercase())).await? else {
        console.error(format!("There's no author {email}."));
        return Ok(1);
    };

    // Names may repeat, so revoke every token that has this one...
    let mut tokens = PersonalAccessToken::of(&user).await?;
    tokens.retain(|token| token.name == name);

    if tokens.is_empty() {
        console.error(format!("{email} has no token named {name}."));
        return Ok(1);
    }

    for token in &tokens {
        token.revoke().await?;
    }

    console.success(format!("Revoked: {name}."));

    Ok(0)
}
