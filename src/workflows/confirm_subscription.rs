use laravel::mail;
use laravel::model::update;
use laravel::prelude::*;
use laravel::queue::Queueable;
use laravel::url;
use laravel::workflow::{Run, Token, workflow};

use crate::http::handlers::subscriptions;
use crate::mail::ConfirmSubscriptionMail;
use crate::models::Subscriber;

/// The wait token: "subscribers.42.confirmed", carrying a bool.
pub fn confirmation(subscriber_id: i64) -> Token<bool> {
    Token::new(format!("subscribers.{subscriber_id}.confirmed"))
}

#[derive(Queueable)]
pub struct ConfirmSubscription {
    pub subscriber_id: i64,
}

#[workflow]
impl ConfirmSubscription {
    async fn handle(self, run: &Run) -> laravel::Result<()> {
        run.step("send the confirmation email", self.send_email()).await?;

        let confirmed = run
            .wait_for(confirmation(self.subscriber_id))
            .timeout(3.days())
            .await?;

        match confirmed {
            Some(true) => run.step("mark as confirmed", self.confirm()).await,
            _ => run.step("forget the address", self.forget()).await,
        }
    }
}

impl ConfirmSubscription {
    async fn send_email(&self) -> laravel::Result<()> {
        let subscriber = Subscriber::find_or_fail(self.subscriber_id).await?;
        let url = url::temporary_signed_route(subscriptions::show, 3.days(), &subscriber)?;

        mail::to(subscriber.email.as_str())
            .send(ConfirmSubscriptionMail { url })
            .await?;

        Ok(())
    }

    async fn confirm(&self) -> laravel::Result<()> {
        if let Some(mut subscriber) = Subscriber::find(self.subscriber_id).await? {
            update!(subscriber { confirmed_at: laravel::now() }).await?;
        }

        Ok(())
    }

    async fn forget(&self) -> laravel::Result<()> {
        Subscriber::destroy([self.subscriber_id]).await?;

        Ok(())
    }
}
