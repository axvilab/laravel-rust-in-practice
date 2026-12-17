use laravel::prelude::*;
use laravel::validation::{Rule, Rules};
use laravel::view::View;
use laravel_comments::{Author, CommentModel, Status, ThreadPage};

use crate::models::{Comment, Post, User};

#[laravel::input]
#[validate(anyone, rules = Self::rules)]
pub struct NewComment {
    #[validate(max_length(80).message("The name is too long: :max characters at most."))]
    pub author_name: Option<String>,
    #[validate(email.message("That doesn't look like an email."), max_length(255))]
    pub author_email: Option<String>,
    #[validate(
        required.message("The comment is empty."),
        max_length(2000).message("Too long: :max characters at most."),
    )]
    pub body: String,
    /// The comment this one answers.
    pub parent_id: Option<i64>,
}

impl NewComment {
    /// We know who an author is. A guest has to say.
    async fn rules(&self, request: &Request, rules: Rules) -> laravel::Result<Rules> {
        if request.user::<User>().await?.is_some() {
            return Ok(rules);
        }

        Ok(rules
            .field("author_name", [Rule::required().message("What's your name?")])
            .field("author_email", [Rule::required().message("Where can the author answer you?")]))
    }
}

/// The threads under a post. Open pages load them again when something changes.
pub async fn index(post: Post) -> laravel::Result<View> {
    laravel::abort_if(!post.is_visible(), 404)?;

    Ok(view("comments.threads", data! { page => threads(&post).await?, post }))
}

/// POST /posts/{post}/comments
pub async fn store(post: Post, request: Request) -> laravel::Result<Response> {
    laravel::abort_if(!post.is_visible(), 404)?;

    let htmx = request.header("hx-request").is_some();
    let input = match request.validate::<NewComment>().await {
        Ok(input) => input,
        Err(laravel::validation::ValidationError::Invalid(errors)) if htmx => {
            return Ok(view("comments.form", data! { post })
                .with_errors(errors)
                .with_input(&request)
                .with_status(StatusCode::UNPROCESSABLE_ENTITY)
                .with_header("hx-retarget", "#comment-form")
                .with_header("hx-reswap", "outerHTML")
                .into_response());
        }
        Err(error) => return Err(error.into()),
    };

    let user: Option<User> = request.user().await?;
    let author = match &user {
        Some(user) => Author::user(user),
        None => Author::guest(
            input.author_name.as_deref().unwrap_or_default(),
            input.author_email.as_deref().unwrap_or_default(),
        ),
    };

    let comment = match input.parent_id {
        Some(id) => {
            // Only a comment of this very post can be answered from its page...
            let parent = Comment::on(post.clone()).filter(Comment::id.eq(id)).first().await?;
            let Some(mut parent) = parent else {
                laravel::abort!(404);
            };
            parent.reply(author, &input.body).await?
        }
        None => Comment::post(post.clone(), author, &input.body).await?,
    };

    let notice = (comment.status == Status::Pending)
        .then_some("Thank you! Your comment will appear once the author has read it.");

    if !htmx {
        let back = Redirect::back();
        return Ok(match notice {
            Some(notice) => back.with("status", notice).into_response(),
            None => back.into_response(),
        });
    }

    let page = threads(&post).await?;

    Ok(view("comments.created", data! { page, post, notice, oob => true }).into_response())
}

pub async fn threads(post: &Post) -> laravel::Result<ThreadPage<Comment>> {
    Comment::threads(post.clone()).depth(3).per_page(50).get().await
}
