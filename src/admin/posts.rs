use laravel::db::Builder;
use laravel::http::UploadedFile;
use laravel::model::CreateBuilder;
use navis::{
    Action, ActionName, Actions, Direction, Done, FileKind, Form, Icon, PageContext, RecordContext, Resource, Table,
};

use crate::models::{Post, PostPolicy, User};

#[laravel::input(fills = Post)]
#[validate(anyone)]
#[derive(navis::Fields)]
pub struct StorePost {
    #[validate(required, max_length(255))]
    pub title: String,
    #[validate(max_length(500))]
    pub excerpt: Option<String>,
    #[validate(required)]
    pub body: String,
    #[fill(skip)]
    #[validate(max_items(5))]
    pub tags: Vec<i64>,
    #[fill(skip)]
    #[validate(image, max_kilobytes(2048))]
    pub cover_path: Option<UploadedFile>,
}

pub const PUBLISH: ActionName<Posts> = ActionName::new("publish");

pub struct Posts;

#[navis::resource(input = StorePost, policy = PostPolicy, files(cover_path), sync(tags))]
impl Resource for Posts {
    type Model = Post;
    const ICON: Icon = Icon::FileText;
    const SORT: i32 = 1;

    /// An author sees their own posts, as at /admin.
    fn query(query: Builder<Post>, user: &User) -> Builder<Post> {
        query.filter(Post::user_id.eq(user.id))
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table
            .column(Post::cover_path)
            .image()
            .label("Cover")
            .column(Post::title)
            .searchable()
            .sortable()
            .column(Post::tags)
            .column(Post::published_at)
            .label("Published")
            .date()
            .sortable()
            .placeholder("Draft")
            .filter(Post::tags)
            .filter(Post::published_at)
            .tab("Published", Post::published_at.is_not_null())
            .tab("Drafts", Post::published_at.is_null())
            .default_sort(Post::created_at, Direction::Descending)
    }

    fn form(form: Form<Post>) -> Form<Post> {
        form.field(Post::title)
            .autofocus()
            .field(Post::tags)
            .field(Post::excerpt)
            .textarea()
            .field(Post::body)
            .label("Text")
            .markdown()
            .field(StorePost::cover_path)
            .label("Cover")
            .accept(FileKind::Image)
            .directory("covers")
    }

    fn actions(actions: Actions<Post>) -> Actions<Post> {
        actions.row(
            Action::new(PUBLISH)
                .icon(Icon::Send)
                .confirm("Publish :title and tell the subscribers?")
                .allowed(|cx: &RecordContext<User, Post>| cx.record().published_at.is_none())
                .run(async |cx: RecordContext<User, Post>| {
                    cx.into_record().publish().await?;
                    Ok(Done::notice("Published"))
                }),
        )
    }

    /// Whoever writes a post is its author.
    async fn store(
        cx: PageContext<User>,
        _input: &StorePost,
        create: CreateBuilder<Post>,
    ) -> navis::Result<Post> {
        create.set(Post::user_id, cx.user().id).await
    }
}
