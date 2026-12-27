use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("credits", |table| {
            table.id();
            table.foreign_id("title_id").constrained().cascade_on_delete();
            table.foreign_id("name_id").constrained().cascade_on_delete();
            table.string("category");
            table.string("job").nullable();
            table.string("characters").nullable();
            table.integer("ordering").default(0);
            table.boolean("uncredited").default(false);
            table.timestamps();

            table.index(["title_id", "category", "ordering"]);
            table.index(["name_id", "category"]);
        })
        .await
}
