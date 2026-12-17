use laravel::db::Builder;
use laravel::model::morph;
use laravel::prelude::*;

use crate::models::{Post, User};

/// What can be commented on.
#[morph]
pub enum Commentable {
    Post(Post),
}

laravel_comments::comment_model! {
    pub struct Comment {
        commentable: Commentable,
        author: User,
    }
}

impl Comment {
    /// The comments under this author's posts.
    pub fn for_author(user_id: i64) -> Builder<Comment> {
        Comment::query().has_where(Comment::commentable.of::<Post>(), Post::user_id.eq(user_id))
    }
}
