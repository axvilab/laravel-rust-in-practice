use laravel::model::{BelongsToMany, Draft, Faker, Hooks, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::Post;

#[model(hooks, route_key = "slug")]
pub struct Tag {
    pub id: i64,
    pub name: String,
    pub slug: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to_many]
    pub posts: BelongsToMany<Post>,
}

impl Tag {
    pub const MAX_LENGTH: usize = 30;

    /// "Rust, laravel , " -> "Rust", "laravel"
    pub fn split(list: &str) -> impl Iterator<Item = &str> {
        list.split(',').map(str::trim).filter(|name| !name.is_empty())
    }

    /// "Rust", "laravel", "rust" -> the Rust and Laravel tags, created if missing
    pub async fn from_names(names: impl Iterator<Item = &str>) -> laravel::Result<Vec<Tag>> {
        let mut tags: Vec<Tag> = Vec::new();

        for name in names {
            let slug = crate::support::slug(name);

            if tags.iter().any(|tag| tag.slug == slug) {
                continue;
            }

            let tag = Tag::first_or_create(Tag::slug.eq(&slug), create!(Tag { name, slug: &slug, .. }))
                .await?;
            tags.push(tag);
        }

        Ok(tags)
    }
}

impl Hooks for Tag {
    async fn creating(tag: &mut Draft<Self>) -> laravel::Result<()> {
        if tag.get(Tag::slug).is_none()
            && let Some(name) = tag.get(Tag::name)
        {
            let slug = crate::support::slug(name);
            tag.set(Tag::slug, slug);
        }

        Ok(())
    }
}

#[factory(Tag)]
pub struct TagFactory;

impl TagFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Tag> {
        create!(Tag {
            name: fake.unique().word(),
        })
    }
}
