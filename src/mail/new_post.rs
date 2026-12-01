use laravel::mail::Mailable;
use laravel::prelude::*;

use crate::http::handlers::posts;
use crate::models::Post;

#[derive(Mailable)]
#[mail(subject = "New post: {title}", view = "mail.new-post")]
pub struct NewPost {
    pub title: String,
    pub excerpt: Option<String>,
    pub url: String,
}

impl NewPost {
    pub fn new(post: &Post) -> laravel::Result<Self> {
        Ok(Self {
            title: post.title.clone(),
            excerpt: post.excerpt.clone(),
            url: route!(posts::show, post)?,
        })
    }
}
