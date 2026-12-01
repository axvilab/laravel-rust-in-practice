use laravel::prelude::*;
use laravel::view::View;
use laravel::workflow::{self, Resumed};

use crate::models::Subscriber;
use crate::workflows::confirmation;

/// GET: the page from the email. It only shows a button,
/// so a mail scanner that opens every link confirms nothing.
pub async fn show(subscriber: Subscriber, request: Request) -> View {
    let action = request.full_url();

    view("subscriptions.show", data! { email => subscriber.email, action })
}

/// POST: the person pressed the button.
pub async fn store(subscriber: Subscriber) -> laravel::Result<View> {
    let resumed = workflow::resume(confirmation(subscriber.id), true).await?;
    let expired = resumed == Resumed::NotFound;

    Ok(view("subscriptions.confirmed", data! { expired }))
}
