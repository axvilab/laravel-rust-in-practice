use laravel::prelude::*;
use laravel::task;
use navis::block::{Button, Grid, Stat};
use navis::{Columns, Icon, Page, PageContext, url};

use super::Posts;
use crate::models::{Comment, Post, Subscriber, User};

/// The first page of the panel: the numbers of chapter 17's dashboard.
#[navis::page(dashboard)]
pub async fn home(cx: PageContext<User>) -> navis::Result<Page> {
    let user = cx.user();

    let (published, drafts, subscribers, comments) = task::try_join!(
        user.posts().filter(Post::is_published()).count(),
        user.posts().filter(Post::published_at.is_null()).count(),
        Subscriber::query().filter(Subscriber::is_confirmed()).count(),
        Comment::query()
            .has_where(Comment::post, Post::user_id.eq(user.id))
            .filter(Comment::created_at.ge(laravel::now().minus(7.days())))
            .count(),
    )?;

    Ok(Page::new(format!("Hello, {}", user.name))
        .actions([Button::link("New post", url::create::<Posts>()).icon(Icon::Plus)])
        .add(
            Grid::new(Columns::Four)
                .add(Stat::new("Published", published))
                .add(Stat::new("Drafts", drafts))
                .add(Stat::new("Subscribers", subscribers))
                .add(Stat::new("Comments this week", comments)),
        ))
}
