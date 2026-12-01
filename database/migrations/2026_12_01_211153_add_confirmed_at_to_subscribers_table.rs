use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("subscribers", |table| {
            table.timestamp("confirmed_at").nullable();
        })
        .await?;

    // Everyone who subscribed before this step did so without a confirmation email.
    // Keep them: without this line they'd silently stop getting new posts after the deploy...
    tx.query("UPDATE subscribers SET confirmed_at = created_at").statement().await?;

    Ok(())
}
