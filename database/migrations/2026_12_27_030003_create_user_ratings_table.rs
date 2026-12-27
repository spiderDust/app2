use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("user_ratings", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.foreign_id("title_id").constrained().cascade_on_delete();
            table.integer("score");
            table.boolean("is_public").default(true);
            table.timestamps();

            table.unique(["user_id", "title_id"]);
            table.index(["title_id"]);
        })
        .await
}
