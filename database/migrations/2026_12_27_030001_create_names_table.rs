use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("names", |table| {
            table.id();
            table.string("imdb_id").unique();
            table.string("primary_name");
            table.integer("birth_year").nullable();
            table.integer("death_year").nullable();
            table.json("primary_professions").nullable();
            table.text("biography").nullable();
            table.string("primary_image_url").nullable();
            table.integer("popularity").default(0);
            table.timestamps();

            table.index(["popularity"]);
            table.full_text(["primary_name"]);
        })
        .await
}
