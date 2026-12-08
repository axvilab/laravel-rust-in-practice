use laravel::mail::Mailable;
use laravel::prelude::*;
use serde::{Deserialize, Serialize};

use crate::http::handlers::posts;
use crate::models::Post;

#[derive(Mailable)]
#[mail(subject = "What's new this week", view = "mail.weekly-digest")]
pub struct WeeklyDigest {
    pub posts: Vec<DigestItem>,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct DigestItem {
    pub title: String,
    pub url: String,
}

impl DigestItem {
    pub fn new(post: &Post) -> laravel::Result<Self> {
        Ok(Self {
            title: post.title.clone(),
            url: route!(posts::show, post)?,
        })
    }
}
