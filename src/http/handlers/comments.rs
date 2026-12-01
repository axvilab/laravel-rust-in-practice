use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::ValidationError;

use crate::events::CommentPosted;
use crate::models::{Comment, Post};

#[laravel::input(fills = Comment)]
#[validate(anyone)]
pub struct NewComment {
    #[validate(
        required.message("What's your name?"),
        max_length(80).message("The name is too long: :max characters at most."),
    )]
    pub author_name: String,
    #[validate(
        required.message("The comment is empty."),
        max_length(2000).message("Too long: :max characters at most."),
    )]
    pub body: String,
}

/// POST /posts/{post}/comments
pub async fn store(post: Post, request: Request) -> laravel::Result<Response> {
    laravel::abort_if(!post.is_visible(), 404)?;

    let input = match request.validate::<NewComment>().await {
        Ok(input) => input,
        // htmx puts the response into the comment list, so the usual redirect back would put a
        // whole page there. Send the form with its errors instead, aimed at the form itself...
        Err(ValidationError::Invalid(errors)) if request.header("hx-request").is_some() => {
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

    let comment = create!(Comment { post: &post, ..input }).await?;

    let html = view("comments.item", data! { comment }).render()?.into_string();

    CommentPosted {
        post_id: post.id,
        comment_id: comment.id,
        html,
    }
    .dispatch()
    .await?;

    // Without JavaScript the form posts normally: back to the post, which lists the comment...
    if request.header("hx-request").is_none() {
        return Ok(Redirect::back().into_response());
    }

    // htmx appends the comment, and the empty form replaces the old one, errors and all...
    Ok(view("comments.created", data! { comment, post, oob => true }).into_response())
}
