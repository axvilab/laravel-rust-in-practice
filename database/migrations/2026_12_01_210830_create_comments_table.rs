use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("comments", |table| {
            table.id();
            table.foreign_id("post_id").constrained().cascade_on_delete();
            table.string("author_name").length(80);
            table.text("body");
            table.timestamps();

            table.index(["post_id", "created_at"]);
        })
        .await
}
