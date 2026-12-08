use laravel::mail;
use laravel::queue::{Queueable, job};
use laravel::stream::TryStreamExt;

use crate::mail::NewPost;
use crate::models::{Post, Subscriber};

#[derive(Queueable)]
pub struct NotifySubscribers {
    pub post_id: i64,
}

#[job(tries = 3, backoff = [10.seconds(), 1.minutes()])]
impl NotifySubscribers {
    async fn handle(self) -> laravel::Result<()> {
        let Some(post) = Post::find(self.post_id).await? else {
            // The post was deleted before the worker got to it...
            return Ok(());
        };

        let mut pages = Subscriber::query()
            .filter(Subscriber::is_confirmed())
            .chunk_by_id(100);

        while let Some(subscribers) = pages.try_next().await? {
            for subscriber in subscribers {
                mail::to(subscriber.email.as_str())
                    .queue(NewPost::new(&post)?)
                    .await?;
            }
        }

        Ok(())
    }
}
