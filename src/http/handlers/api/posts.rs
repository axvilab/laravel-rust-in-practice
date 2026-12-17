use laravel::db;
use laravel::http::Created;
use laravel::pagination::Paginator;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::Serialize;

use crate::http::handlers::posts;
use crate::models::{Post, Tag, User};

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
    #[fill(skip)]
    #[serde(default)]
    #[validate(max_items(5), distinct, each(required, max_length(30)))]
    pub tags: Vec<String>,
    #[fill(skip)]
    pub source: Option<Source>,
}

#[laravel::input]
pub struct Source {
    #[validate(required, max_length(100))]
    pub name: String,
    #[validate(required, url("https"), max_length(255))]
    pub url: String,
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
    let (source_name, source_url) = match &input.source {
        Some(source) => (Some(source.name.clone()), Some(source.url.clone())),
        None => (None, None),
    };

    let mut post = db::transaction(async |_| {
        let post = Post::create()
            .user(&user)
            .fill(&input)
            .source_name(source_name)
            .source_url(source_url)
            .await?;

        let tags = Tag::from_names(input.tags.iter().map(String::as_str)).await?;
        let ids: Vec<i64> = tags.iter().map(|tag| tag.id).collect();
        post.tags().sync(&ids).await?;

        Ok(post)
    })
    .await?;

    post.load(Post::tags).await?;

    Ok(Created(post.into()))
}
