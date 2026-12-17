use laravel::inertia;
use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::{Rule, Rules};

use crate::models::{Post, User};

#[laravel::input(fills = Post)]
#[validate(authenticated, rules = Self::rules)]
pub struct QuickDraft {
    #[validate(
        required.message("Give the draft a title."),
        max_length(255).message("The title is too long: :max characters at most."),
    )]
    pub title: String,
    #[validate(required.message("At least one sentence."))]
    pub body: String,
}

impl QuickDraft {
    async fn rules(&self, request: &Request, rules: Rules) -> laravel::Result<Rules> {
        let user: Option<User> = request.user().await?;

        Ok(rules.field(
            "title",
            [Rule::unique(Post::title)
                .filter(Post::user_id.eq(user.map(|user| user.id)))
                .message("You already have a post with this title.")],
        ))
    }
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
