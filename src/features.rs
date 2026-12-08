use laravel::feature::flag;

/// Comments under posts. Off until someone runs `comments:enable`.
#[flag]
pub fn comments() -> bool {
    false
}
