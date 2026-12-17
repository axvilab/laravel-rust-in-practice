use laravel::validation::{Field, Message, RuleError, ValidationRule};

use crate::models::Tag;

/// "Rust, laravel, web": a comma-separated list of short tags, and not too many of them.
pub struct TagList {
    pub max: usize,
}

impl ValidationRule for TagList {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        let Some(list) = field.value.and_then(|value| value.as_str()) else {
            return Ok(());
        };

        let names: Vec<&str> = Tag::split(list).collect();

        if names.len() > self.max {
            return Err(field.reject(
                Message::new("Too many tags: :count, and :max is the limit.")
                    .with("count", names.len().to_string())
                    .with("max", self.max.to_string()),
            ));
        }

        if let Some(name) = names
            .iter()
            .find(|name| name.chars().count() > Tag::MAX_LENGTH)
        {
            return Err(field.reject(
                Message::new("The tag \":tag\" is too long.").with("tag", *name),
            ));
        }

        Ok(())
    }
}
