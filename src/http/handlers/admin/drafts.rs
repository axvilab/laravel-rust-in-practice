use laravel::inertia;
use laravel::model::create;
use laravel::prelude::*;

use crate::models::{Post, User};

#[laravel::input(fills = Post)]
#[validate(authenticated)]
pub struct QuickDraft {
    #[validate(
        required.message("Give the draft a title."),
        max_length(255).message("The title is too long: :max characters at most."),
    )]
    pub title: String,
    #[validate(required.message("At least one sentence."))]
    pub body: String,
}

/// POST /admin/drafts: the quick-draft form on the dashboard
pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<QuickDraft>,
) -> laravel::Result<Redirect> {
    create!(Post { user: &user, ..input }).await?;

    inertia::flash("toast", "Draft saved.")?;

    Ok(Redirect::back())
}
