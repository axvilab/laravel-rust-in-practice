use laravel::head::{self, Head};
use laravel::prelude::*;
use laravel::view::View;

use crate::http::handlers::posts::PER_PAGE;
use crate::models::Post;

#[laravel::query]
pub struct PostSearch {
    #[default]
    #[validate(max_length(100))]
    q: String,
}

pub async fn index(Query(search): Query<PostSearch>, request: Request) -> laravel::Result<View> {
    let q = search.q.trim().to_owned();

    let posts = if q.is_empty() {
        None
    } else {
        Some(
            Post::search(&q)
                .latest(Post::published_at)
                .paginate(PER_PAGE)
                .await?,
        )
    };

    head::merge(Head::new().title("Search").hidden_from_robots());

    // htmx asks for the results only, a browser gets the whole page. When htmx restores
    // history after a cache miss, it sends HX-Request too, but needs the whole page back...
    let partial = request.header("hx-request").is_some()
        && request.header("hx-history-restore-request").is_none();

    // Same URL, two different bodies: caches must keep them apart...
    Ok(view("search.index", data! { q, posts })
        .fragment_if(partial, "results")
        .with_header("vary", "HX-Request"))
}
