use laravel::db::Builder;
use navis::{Direction, Icon, Resource, Table};

use crate::models::{Comment, Post, User};

pub struct Comments;

/// No input struct: comments are read and deleted here, not written.
#[navis::resource(relations(post))]
impl Resource for Comments {
    type Model = Comment;
    const ICON: Icon = Icon::MessageSquare;
    const SORT: i32 = 2;

    /// An author looks after the comments on their own posts.
    fn query(query: Builder<Comment>, user: &User) -> Builder<Comment> {
        query.has_where(Comment::post, Post::user_id.eq(user.id))
    }

    fn table(table: Table<Comment>) -> Table<Comment> {
        table
            .column(Comment::author_name)
            .label("Reader")
            .searchable()
            .column(Comment::body)
            .label("Comment")
            .searchable()
            .column(Comment::post)
            .column(Comment::created_at)
            .label("Written")
            .since()
            .sortable()
            .default_sort(Comment::created_at, Direction::Descending)
    }
}
