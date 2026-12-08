pub mod blog_cache;

use laravel::prelude::*;
use translit::{Transliterator, gost779b_ua};

/// "Привіт, Rust!" -> "pryvit-rust"
///
/// Laravel's own `ascii()` reads Cyrillic by Russian rules ("и" -> "i"),
/// so Ukrainian goes through the GOST 7.79 table first.
pub fn slug(text: &str) -> String {
    let latin = Transliterator::new(gost779b_ua()).convert(text, false);

    latin.ascii().slug()
}
