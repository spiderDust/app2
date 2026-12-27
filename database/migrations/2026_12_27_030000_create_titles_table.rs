use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("titles", |table| {
            table.id();
            table.string("imdb_id").unique();
            table.string("title_type");
            table.string("primary_title");
            table.string("original_title");
            table.boolean("is_adult").default(false);
            table.integer("start_year").nullable();
            table.integer("end_year").nullable();
            table.integer("runtime_minutes").nullable();
            table.text("tagline").nullable();
            table.text("plot_outline").nullable();
            table.string("primary_image_url").nullable();
            table.integer("popularity").default(0);
            table.double("average_rating").nullable();
            table.big_integer("num_votes").default(0);
            table.timestamps();

            table.index(["title_type", "start_year", "average_rating"]);
            table.index(["popularity"]);
            table.full_text(["primary_title", "original_title"]);
        })
        .await
}
