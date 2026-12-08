use laravel::http::Created;
use laravel::model::create;
use laravel::pagination::Paginator;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::Serialize;

use crate::http::handlers::posts;
use crate::models::{Post, User};

/// What the API shows about a post: no body HTML, no internal columns.
#[derive(Serialize)]
pub struct PostResource {
    pub id: i64,
    pub title: String,
    pub slug: String,
    pub excerpt: Option<String>,
    pub url: String,
    pub published_at: Option<Timestamp>,
    pub tags: Vec<String>,
}

impl From<Post> for PostResource {
    fn from(post: Post) -> Self {
        // Paginator::map takes a plain closure, so no `?` and no route!() here...
        let url = laravel::url::to(&format!("/posts/{}", post.slug));
        let tags = match post.tags.try_loaded() {
            Some(tags) => tags.iter().map(|tag| tag.name.clone()).collect(),
            None => Vec::new(),
        };

        Self {
            id: post.id,
            url,
            tags,
            title: post.title,
            slug: post.slug,
            excerpt: post.excerpt,
            published_at: post.published_at,
        }
    }
}

#[laravel::input(fills = Post)]
#[validate(authenticated)]
pub struct NewPost {
    #[validate(required, max_length(255))]
    pub title: String,
    #[validate(max_length(500))]
    pub excerpt: Option<String>,
    #[validate(required)]
    pub body: String,
}

/// GET /api/posts
pub async fn index() -> laravel::Result<Json<Paginator<PostResource>>> {
    let posts = Post::query()
        .filter(Post::is_published())
        .with(Post::tags)
        .order_by(Post::published_at.desc())
        .order_by(Post::id.desc())
        .paginate(posts::PER_PAGE)
        .await?
        .map(PostResource::from);

    Ok(Json(posts))
}

/// GET /api/posts/{post}
pub async fn show(mut post: Post) -> laravel::Result<Json<PostResource>> {
    laravel::abort_if(!post.is_visible(), 404)?;

    post.load(Post::tags).await?;

    Ok(Json(post.into()))
}

/// POST /api/posts: a draft from a script or another service
pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<NewPost>,
) -> laravel::Result<Created<PostResource>> {
    let post = create!(Post { user: &user, ..input }).await?;

    Ok(Created(post.into()))
}
