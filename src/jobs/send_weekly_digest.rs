use laravel::mail;
use laravel::prelude::*;
use laravel::queue::{Queueable, job};
use laravel::stream::TryStreamExt;

use crate::mail::{DigestItem, WeeklyDigest};
use crate::models::{Post, Subscriber};

#[derive(Queueable)]
pub struct SendWeeklyDigest;

#[job]
impl SendWeeklyDigest {
    async fn handle(self) -> laravel::Result<()> {
        let since = laravel::now().minus(7.days());

        let posts = Post::query()
            .filter(Post::is_published() & Post::published_at.ge(since))
            .order_by(Post::published_at.desc())
            .get()
            .await?;

        if posts.is_empty() {
            return Ok(());
        }

        let items = posts
            .iter()
            .map(DigestItem::new)
            .collect::<laravel::Result<Vec<_>>>()?;

        let mut pages = Subscriber::query()
            .filter(Subscriber::is_confirmed())
            .chunk_by_id(100);

        while let Some(subscribers) = pages.try_next().await? {
            for subscriber in subscribers {
                mail::to(subscriber.email.as_str())
                    .queue(WeeklyDigest { posts: items.clone() })
                    .await?;
            }
        }

        Ok(())
    }
}
