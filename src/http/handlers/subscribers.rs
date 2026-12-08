use laravel::model::create;
use laravel::prelude::*;

use crate::models::Subscriber;

#[laravel::input(fills = Subscriber)]
#[validate(anyone, form = "subscribe")]
pub struct Subscribe {
    #[transform(lowercase)]
    #[validate(
        required.message("Enter your email."),
        email.message("That doesn't look like an email."),
        max_length(255),
        unique(Subscriber::email).message("This address is already subscribed."),
    )]
    pub email: String,
}

pub async fn store(Valid(input): Valid<Subscribe>) -> laravel::Result<Redirect> {
    create!(Subscriber { ..input }).await?;

    Ok(Redirect::back().with("status", "Thanks! New posts will come to your inbox."))
}
