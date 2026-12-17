use laravel::db::Builder;
use laravel::prelude::*;
use laravel_comments::{CommentModel, Status};
use navis::{Action, Actions, Color, Direction, Done, Icon, RecordContext, Resource, Table};

use crate::models::{Comment, Post, User};

pub const APPROVE: navis::ActionName<Comments> = navis::ActionName::new("approve");

pub struct Comments;

/// No input struct: comments are judged here, not written.
#[navis::resource(relations(commentable))]
impl Resource for Comments {
    type Model = Comment;
    const ICON: Icon = Icon::MessageSquare;
    const SORT: i32 = 2;

    /// An author looks after the comments on their own posts.
    fn query(query: Builder<Comment>, user: &User) -> Builder<Comment> {
        query.has_where(Comment::commentable.of::<Post>(), Post::user_id.eq(user.id))
    }

    fn table(table: Table<Comment>) -> Table<Comment> {
        table
            .column(Comment::guest_name)
            .label("Reader")
            .placeholder("Author")
            .searchable()
            .column(Comment::body)
            .label("Comment")
            .searchable()
            .column(Comment::commentable)
            .label("On")
            .column(Comment::status)
            .column(Comment::created_at)
            .label("Written")
            .since()
            .sortable()
            .tab("Waiting", Comment::status.eq(Status::Pending))
            .tab("Spam", Comment::status.eq(Status::Spam))
            .default_sort(Comment::created_at, Direction::Descending)
    }

    fn actions(actions: Actions<Comment>) -> Actions<Comment> {
        actions
            .row(
                Action::new(APPROVE)
                    .icon(Icon::Check)
                    .allowed(|cx: &RecordContext<User, Comment>| cx.record().status != Status::Approved)
                    .run(async |cx: RecordContext<User, Comment>| {
                        cx.into_record().approve().await?;
                        Ok(Done::notice("Everyone can see it now"))
                    }),
            )
            .row(
                Action::new("spam")
                    .icon(Icon::Ban)
                    .color(Color::Danger)
                    .allowed(|cx: &RecordContext<User, Comment>| cx.record().status != Status::Spam)
                    .run(async |cx: RecordContext<User, Comment>| {
                        cx.into_record().mark_spam().await?;
                        Ok(Done::notice("Marked as spam"))
                    }),
            )
    }
}
