use laravel::auth::{Access, policy};
use laravel::db::{self, Condition};
use laravel::head::schema::{BlogPosting, Person};
use laravel::head::{Head, OgImage, OgType};
use laravel::model::{BelongsTo, BelongsToMany, MorphMany, Draft, Faker, Hooks, IntoCreate, create, factory, model, update};
use laravel::db::Builder;
use laravel::prelude::*;
use laravel::search::Searchable;
use laravel::storage;
use laravel::time::Timestamp;
use laravel_comments::CommentModel;

use crate::jobs::NotifySubscribers;
use crate::models::{Comment, Tag, User};

#[model(hooks, searchable, route_key = "slug")]
pub struct Post {
    pub id: i64,
    pub user_id: Option<i64>,
    #[search]
    pub title: String,
    pub slug: String,
    #[search]
    pub excerpt: Option<String>,
    #[search]
    pub body: String,
    #[search(filterable, sortable)]
    pub published_at: Option<Timestamp>,
    pub cover_path: Option<String>,
    pub source_name: Option<String>,
    pub source_url: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<Option<User>>,
    #[belongs_to_many]
    pub tags: BelongsToMany<Tag>,
    #[morph_many(Comment::commentable, filter = Comment::where_visible())]
    pub comments: MorphMany<Comment>,
}

impl Post {
    pub fn is_published() -> Condition {
        Post::published_at.is_not_null() & Post::published_at.le(laravel::now())
    }

    pub fn is_visible(&self) -> bool {
        self.published_at
            .is_some_and(|at| at <= laravel::now().timestamp())
    }
}

impl Post {
    /// Makes a draft public and tells the subscribers, once. Every button that publishes calls this.
    pub async fn publish(&mut self) -> laravel::Result<()> {
        if self.published_at.is_some() {
            return Ok(());
        }

        db::transaction(async |_| {
            update!(self { published_at: laravel::now() }).await?;
            NotifySubscribers { post_id: self.id }.dispatch().await?;

            Ok(())
        })
        .await
    }
}

impl Searchable for Post {
    fn indexed(query: Builder<Self>) -> Builder<Self> {
        query.filter(Post::is_published()).with(Post::tags)
    }
}

impl From<&Post> for Head {
    fn from(post: &Post) -> Self {
        let mut head = Head::new().title(&post.title).og_type(OgType::Article);
        let mut schema = BlogPosting::new().headline(&post.title);

        if let Some(excerpt) = &post.excerpt {
            head = head.description(excerpt);
            schema = schema.description(excerpt);
        }

        if let Some(cover) = &post.cover_path {
            let url = laravel::url::to(&format!("/storage/{cover}"));
            head = head.og_image(OgImage::new(&url).alt(&post.title));
            schema = schema.image(url);
        }

        // First published elsewhere: tell search engines which page is the original...
        if let Some(url) = &post.source_url {
            head = head.canonical_url(url);
        }

        if let Some(published_at) = post.published_at {
            schema = schema.date_published(published_at);
        }

        if let Some(Some(author)) = post.user.try_loaded() {
            schema = schema.author(Person::new().name(&author.name));
        }

        head.schema(schema)
    }
}

impl Hooks for Post {
    async fn creating(post: &mut Draft<Self>) -> laravel::Result<()> {
        if post.get(Post::slug).is_none()
            && let Some(title) = post.get(Post::title)
        {
            let slug = unique_slug(&crate::support::slug(title)).await?;
            post.set(Post::slug, slug);
        }

        Ok(())
    }

    async fn deleting(&self) -> laravel::Result<()> {
        // A comment may belong to any model, so the database has no foreign key to do this for us...
        Comment::on(self.clone()).delete().await?;

        if let Some(path) = &self.cover_path {
            storage::disk("public")?.delete(path).await?;
        }

        Ok(())
    }
}

pub struct PostPolicy;

#[policy]
impl PostPolicy {
    pub fn view_any(_user: &User) -> Access {
        Access::allow()
    }

    pub fn create(_user: &User) -> Access {
        Access::allow()
    }

    pub fn view(user: &User, post: &Post) -> Access {
        Self::owns(user, post)
    }

    pub fn update(user: &User, post: &Post) -> Access {
        Self::owns(user, post)
    }

    pub fn delete(user: &User, post: &Post) -> Access {
        Self::owns(user, post)
    }
}

impl PostPolicy {
    // 404 instead of 403: a stranger shouldn't learn the post exists
    fn owns(user: &User, post: &Post) -> Access {
        if post.user_id == Some(user.id) {
            Access::allow()
        } else {
            Access::deny_as_not_found()
        }
    }
}

/// "hello-rust", then "hello-rust-2", "hello-rust-3" while the slug is taken.
async fn unique_slug(base: &str) -> laravel::Result<String> {
    let mut slug = base.to_owned();
    let mut suffix = 2;

    while Post::query().filter(Post::slug.eq(&slug)).exists().await? {
        slug = format!("{base}-{suffix}");
        suffix += 1;
    }

    Ok(slug)
}

#[factory(Post)]
pub struct PostFactory;

impl PostFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Post> {
        create!(Post {
            title: fake.sentence(),
            body: fake.paragraphs(3),
        })
    }

    pub fn published(self) -> Self {
        self.state(|post, fake| post.published_at(fake.past(30.days())))
    }
}
