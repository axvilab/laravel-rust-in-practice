use laravel::console::{Console, command};
use laravel::hash::Password;
use laravel::model::{Fill, create};
use laravel::validation::{Validate, ValidationError};

use crate::models::User;

#[derive(Validate, Fill)]
#[fills(User)]
struct NewAuthor {
    #[validate(required, max_length(255))]
    name: String,
    #[validate(
        required,
        email,
        max_length(255),
        unique(User::email).message("An author with this email already exists."),
    )]
    email: String,
    #[validate(required, password)]
    password: Password,
}

/// Create an author who can log in to the admin.
#[command("authors:create")]
pub async fn create_author(console: &mut Console) -> laravel::Result<u8> {
    let name = console.ask("Author name").required(true).await?;
    let email = console
        .ask("Email")
        .placeholder("author@example.com")
        .required(true)
        .await?;
    let password = console.password("Password").required(true).await?;

    let author = NewAuthor {
        name,
        email: email.trim().to_lowercase(),
        password: password.into(),
    };

    match author.validate().await {
        Ok(()) => {}
        Err(ValidationError::Invalid(errors)) => {
            for (_field, messages) in errors.errors() {
                for message in messages {
                    console.error(message);
                }
            }
            return Ok(1);
        }
        Err(ValidationError::Failed(error)) => return Err(error),
    }

    let user = create!(User { ..author }).await?;

    console.success(format!("Author {} created.", user.name));

    Ok(0)
}
