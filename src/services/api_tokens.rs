use laravel::auth::RequestGuard;
use laravel::container::singleton;
use laravel::model::update;
use laravel::prelude::*;
use sha2::{Digest, Sha256};

use crate::models::User;

/// Finds the user by `Authorization: Bearer <token>`. No session, no cookies.
#[singleton]
pub struct ApiTokens;

impl RequestGuard for ApiTokens {
    type User = User;

    async fn user(&self, request: &mut Request) -> laravel::Result<Option<User>> {
        let Some(token) = request.bearer_token() else {
            return Ok(None);
        };

        User::first_where(User::api_token.eq(hash(token))).await
    }
}

impl ApiTokens {
    /// Make a new token for the user and return it. Only its hash is saved.
    pub async fn issue(user: &mut User) -> laravel::Result<String> {
        let token = laravel::str::random(40);

        update!(user { api_token: hash(&token) }).await?;

        Ok(token)
    }
}

fn hash(token: &str) -> String {
    hex::encode(Sha256::digest(token))
}
