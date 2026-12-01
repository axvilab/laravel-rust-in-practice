use laravel::event::Event;

/// A new comment, sent to everyone who has the post open.
#[derive(Event)]
#[event(broadcast(public = "posts.{post_id}", name = "comment.posted"))]
pub struct CommentPosted {
    pub post_id: i64,
    pub comment_id: i64,
    /// The comment already rendered by the server, ready to insert.
    pub html: String,
}
