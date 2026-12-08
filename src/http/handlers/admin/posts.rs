use laravel::db;
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::view::View;
use serde::Serialize;

use crate::models::{Post, PostPolicy, Tag, User};

#[laravel::input(fills = Post)]
#[validate(authenticated)]
pub struct PostForm {
    #[validate(
        required.message("Give the post a title."),
        max_length(255).message("The title is too long: :max characters at most."),
    )]
    pub title: String,
    #[validate(max_length(500).message("The excerpt is too long: :max characters at most."))]
    pub excerpt: Option<String>,
    #[validate(required.message("A post needs some text."))]
    pub body: String,
    #[fill(skip)]
    #[serde(default)]
    pub published: bool,
    #[fill(skip)]
    #[validate(max_length(200).message("Too many tags: :max characters at most."))]
    pub tags: Option<String>,
}

#[derive(Serialize, Default)]
struct FormValues {
    title: String,
    excerpt: String,
    body: String,
    published: bool,
    tags: String,
}

#[laravel::auth::page(home)]
pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<View> {
    let posts = user
        .posts()
        .order_by(Post::created_at.desc())
        .get()
        .await?;

    Ok(view("admin.posts.index", data! { posts }))
}

pub async fn create() -> View {
    view("admin.posts.form", data! { form => FormValues::default(), post => () })
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<PostForm>,
) -> laravel::Result<Redirect> {
    db::transaction(async |_| {
        let mut create = Post::create().user(&user).fill(&input);

        if input.published {
            create = create.published_at(laravel::now());
        }

        let post = create.await?;
        sync_tags(&post, input.tags.as_deref()).await
    })
    .await?;

    Ok(redirect!(index).with("status", "Post created."))
}

pub async fn edit(Authenticated(user): Authenticated<User>, mut post: Post) -> laravel::Result<View> {
    user.authorize(PostPolicy::update, &post).await?;
    post.load(Post::tags).await?;

    let form = FormValues {
        title: post.title.clone(),
        excerpt: post.excerpt.clone().unwrap_or_default(),
        body: post.body.clone(),
        published: post.published_at.is_some(),
        tags: post.tags.iter().map(|tag| tag.name.as_str()).collect::<Vec<_>>().join(", "),
    };

    Ok(view("admin.posts.form", data! { form, post }))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut post: Post,
    Valid(input): Valid<PostForm>,
) -> laravel::Result<Redirect> {
    user.authorize(PostPolicy::update, &post).await?;

    let was_published = post.published_at.is_some();

    db::transaction(async |_| {
        let mut update = post.update().fill(&input);

        match (was_published, input.published) {
            (false, true) => update = update.published_at(laravel::now()),
            (true, false) => update = update.published_at(None::<Timestamp>),
            _ => {}
        }

        update.await?;
        sync_tags(&post, input.tags.as_deref()).await
    })
    .await?;

    Ok(redirect!(index).with("status", "Post saved."))
}

pub async fn destroy(Authenticated(user): Authenticated<User>, post: Post) -> laravel::Result<Redirect> {
    user.authorize(PostPolicy::delete, &post).await?;

    post.delete().await?;

    Ok(redirect!(index).with("status", "Post deleted."))
}

async fn sync_tags(post: &Post, list: Option<&str>) -> laravel::Result<()> {
    let tags = Tag::from_list(list.unwrap_or_default()).await?;
    let ids: Vec<i64> = tags.iter().map(|tag| tag.id).collect();

    post.tags().sync(&ids).await?;

    Ok(())
}
