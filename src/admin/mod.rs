mod comments;
mod home;
mod posts;
mod subscribers;
mod tags;

pub use comments::{APPROVE, Comments};
pub use posts::{PUBLISH, Posts, StorePost};
pub use subscribers::Subscribers;
pub use tags::{StoreTag, Tags};

use laravel::model::create;
use navis::{NewUser, Panel};

use crate::models::User;

/// The ready-made panel, next to the admin written by hand at /admin.
pub fn panel() -> Panel<User> {
    Panel::<User>::new()
        .path("/panel")
        .brand("Rust Notes")
        .make_user(async |new: NewUser| {
            create!(User {
                name: new.name,
                email: new.email,
                password: new.password,
            })
            .await
        })
}
