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
