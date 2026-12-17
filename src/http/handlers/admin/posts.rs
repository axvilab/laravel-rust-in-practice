use laravel::db;
use laravel::head::{self, Head};
use laravel::http::UploadedFile;
use laravel::storage;
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::view::View;
use serde::Serialize;

use crate::jobs::NotifySubscribers;
use crate::models::{Post, PostPolicy, Tag, User};
use crate::rules::TagList;
use crate::support::blog_cache;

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
    #[validate(TagList { max: 5 })]
    pub tags: Option<String>,
    #[fill(skip)]
    #[validate(
        image.message("The cover must be an image: PNG, JPEG, GIF or WebP."),
        max_kilobytes(2048).message("The cover is too big: 2 MB at most."),
    )]
    pub cover: Option<UploadedFile>,
    #[fill(skip)]
    #[serde(default)]
    pub remove_cover: bool,
    #[fill(skip)]
    #[serde(default)]
    pub crossposted: bool,
    #[fill(skip)]
    #[validate(
        required_if_accepted(crossposted).message("Where was it published first?"),
        max_length(100),
        label = "site name",
    )]
    pub source_name: Option<String>,
    #[fill(skip)]
    #[validate(
        required_if_accepted(crossposted).message("Add the address of the original."),
        url("https").message("The address must start with https://."),
        max_length(255),
        label = "address",
    )]
    pub source_url: Option<String>,
}

impl PostForm {
    /// The original's name and address. An unticked box clears both.
    fn source(&self) -> (Option<String>, Option<String>) {
        if self.crossposted {
            (self.source_name.clone(), self.source_url.clone())
        } else {
            (None, None)
        }
    }
}

#[derive(Serialize, Default)]
struct FormValues {
    title: String,
    excerpt: String,
    body: String,
    published: bool,
    tags: String,
    cover_path: Option<String>,
    crossposted: bool,
    source_name: String,
    source_url: String,
}

#[laravel::auth::page(home)]
pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<View> {
    let posts = user
        .posts()
        .order_by(Post::created_at.desc())
        .get()
        .await?;

    head::merge(Head::new().title("My posts"));

    Ok(view("admin.posts.index", data! { posts }))
}

pub async fn create() -> View {
    head::merge(Head::new().title("New post"));

    view("admin.posts.form", data! { form => FormValues::default(), post => () })
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<PostForm>,
) -> laravel::Result<Redirect> {
    let (source_name, source_url) = input.source();

    db::transaction(async |_| {
        let mut create = Post::create()
            .user(&user)
            .fill(&input)
            .source_name(source_name)
            .source_url(source_url);

        if input.published {
            create = create.published_at(laravel::now());
        }

        if let Some(cover) = &input.cover {
            create = create.cover_path(store_cover(cover).await?);
        }

        let post = create.await?;
        sync_tags(&post, input.tags.as_deref()).await?;

        if input.published {
            NotifySubscribers { post_id: post.id }.dispatch().await?;
        }

        Ok(())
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
        cover_path: post.cover_path.clone(),
        crossposted: post.source_url.is_some(),
        source_name: post.source_name.clone().unwrap_or_default(),
        source_url: post.source_url.clone().unwrap_or_default(),
        tags: post.tags.iter().map(|tag| tag.name.as_str()).collect::<Vec<_>>().join(", "),
    };

    head::merge(Head::new().title("Edit post"));

    Ok(view("admin.posts.form", data! { form, post }))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut post: Post,
    Valid(input): Valid<PostForm>,
) -> laravel::Result<Redirect> {
    user.authorize(PostPolicy::update, &post).await?;

    let was_published = post.published_at.is_some();
    let old_cover = post.cover_path.clone();
    let (source_name, source_url) = input.source();

    db::transaction(async |_| {
        let mut update = post
            .update()
            .fill(&input)
            .source_name(source_name)
            .source_url(source_url);

        match (was_published, input.published) {
            (false, true) => update = update.published_at(laravel::now()),
            (true, false) => update = update.published_at(None::<Timestamp>),
            _ => {}
        }

        if let Some(cover) = &input.cover {
            update = update.cover_path(store_cover(cover).await?);
        } else if input.remove_cover {
            update = update.cover_path(None::<String>);
        }

        update.await?;
        sync_tags(&post, input.tags.as_deref()).await?;

        if !was_published && input.published {
            NotifySubscribers { post_id: post.id }.dispatch().await?;
        }

        Ok(())
    })
    .await?;

    if old_cover.is_some() && old_cover != post.cover_path {
        delete_cover(old_cover.as_deref()).await?;
    }

    Ok(redirect!(index).with("status", "Post saved."))
}

pub async fn destroy(Authenticated(user): Authenticated<User>, post: Post) -> laravel::Result<Redirect> {
    user.authorize(PostPolicy::delete, &post).await?;

    post.delete().await?;

    Ok(redirect!(index).with("status", "Post deleted."))
}

async fn store_cover(cover: &UploadedFile) -> laravel::Result<String> {
    cover.store("covers").disk("public").await
}

async fn delete_cover(path: Option<&str>) -> laravel::Result<()> {
    if let Some(path) = path {
        storage::disk("public")?.delete(path).await?;
    }

    Ok(())
}

async fn sync_tags(post: &Post, list: Option<&str>) -> laravel::Result<()> {
    let tags = Tag::from_names(Tag::split(list.unwrap_or_default())).await?;
    let ids: Vec<i64> = tags.iter().map(|tag| tag.id).collect();

    let changes = post.tags().sync(&ids).await?;

    // Tags live in post_tag, so changing only them fires no Post event. We're inside the
    // transaction: forget the cache only once the new tags are committed...
    if !changes.attached.is_empty() || !changes.detached.is_empty() {
        db::after_commit(async || blog_cache::flush().await).await?;
    }

    Ok(())
}
