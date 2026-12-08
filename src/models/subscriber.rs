use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

#[model]
pub struct Subscriber {
    pub id: i64,
    pub email: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[factory(Subscriber)]
pub struct SubscriberFactory;

impl SubscriberFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Subscriber> {
        create!(Subscriber {
            email: fake.unique().email(),
        })
    }
}
