use laravel::head::{self, Head};
use laravel::prelude::*;
use laravel::view::View;

use crate::http::handlers::posts::PER_PAGE;
use crate::models::{Post, Tag};

pub async fn show(tag: Tag) -> laravel::Result<View> {
    let posts = tag
        .posts()
        .query()
        .filter(Post::is_published())
        .with(Post::tags)
        .order_by(Post::published_at.desc())
        .order_by(Post::id.desc())
        .paginate(PER_PAGE)
        .await?;

    head::merge(Head::new().title(format!("#{}", tag.name)));

    Ok(view("tags.show", data! { tag, posts }))
}
