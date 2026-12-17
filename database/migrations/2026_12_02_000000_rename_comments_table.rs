use laravel::db::Transaction;

/// laravel-comments brings a `comments` table of its own, dated December 3. Ours steps aside
/// the day before; 2026_12_17_200000 moves what people wrote.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema().rename("comments", "old_comments").await
}
