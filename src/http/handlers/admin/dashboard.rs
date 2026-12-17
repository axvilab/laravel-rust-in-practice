use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::task;
use laravel::time::ToSpan;
use laravel_comments::CommentModel;
use serde::Serialize;

use crate::models::{Comment, Commentable, Post, Subscriber, User};

#[derive(Serialize)]
struct Stats {
    published: u64,
    drafts: u64,
    subscribers: u64,
    comments_this_week: u64,
}

#[derive(Serialize)]
struct RecentComment {
    author_name: String,
    body: String,
    post_title: String,
}

/// GET /admin/dashboard: an Inertia page, rendered by React.
pub async fn show(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let week_ago = laravel::now().minus(7.days());

    // Four independent queries: run them at the same time instead of one by one
    let (published, drafts, subscribers, comments_this_week) = task::try_join!(
        user.posts().filter(Post::published_at.is_not_null()).count(),
        user.posts().filter(Post::published_at.is_null()).count(),
        Subscriber::query().filter(Subscriber::is_confirmed()).count(),
        Comment::for_author(user.id)
            .filter(Comment::created_at.ge(week_ago))
            .count(),
    )?;

    let stats = Stats { published, drafts, subscribers, comments_this_week };

    // The server sets the title, so crawlers and the browser tab agree...
    head::merge(Head::new().title("Dashboard"));
    let user_id = user.id;

    Ok(inertia::render(
        "Admin/Dashboard",
        props! {
            stats,
            recent_comments => inertia::defer(async move || recent_comments(user_id).await),
        },
    ))
}

async fn recent_comments(user_id: i64) -> laravel::Result<Vec<RecentComment>> {
    let comments = Comment::for_author(user_id)
        .filter(Comment::where_visible())
        .with((Comment::commentable, Comment::author))
        .latest(Comment::created_at)
        .limit(5)
        .get()
        .await?;

    Ok(comments
        .into_iter()
        .map(|comment| {
            let Commentable::Post(post) = &*comment.commentable;
            let author = comment.author.as_ref().map(|user| user.name.clone());

            RecentComment {
                post_title: post.title.clone(),
                author_name: author.or(comment.guest_name).unwrap_or_default(),
                body: comment.body,
            }
        })
        .collect())
}
