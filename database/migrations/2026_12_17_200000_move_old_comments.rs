use laravel::db::{self, Transaction};

/// Every old comment becomes the top of a thread of its own: approved, as everyone has read it.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    db::query!(
        "insert into comments
            (id, commentable_type, commentable_id, thread, lft, rgt, depth,
             guest_name, body, status, created_at, updated_at)
         select id, 'post', post_id, 'old-' || id, 1, 2, 0,
                author_name, body, 'approved', created_at, updated_at
         from old_comments"
    )
    .statement()
    .await?;

    // The ids came with the rows, so the counter has to be told where to go on...
    db::query!(
        "select setval(pg_get_serial_sequence('comments', 'id'),
                       coalesce((select max(id) from comments), 1))"
    )
    .statement()
    .await?;

    tx.schema().drop("old_comments").await
}
