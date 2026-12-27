use laravel::testing::prelude::*;

#[laravel::test]
async fn home_lists_top_rated_and_popular_titles(app: Application) {
    app.seed(app::seeders::database).await;

    app.get("/")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Home")
        .has("top_rated")
        .has("popular");
}

#[laravel::test]
async fn title_page_shows_credits(app: Application) {
    app.seed(app::seeders::database).await;

    app.get("/titles/tt0111161")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Titles/Show")
        .equals("title.primary_title", "The Shawshank Redemption")
        .has("credits");
}

#[laravel::test]
async fn name_page_shows_filmography(app: Application) {
    app.seed(app::seeders::database).await;

    app.get("/names/nm0000209")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Names/Show")
        .equals("name.primary_name", "Tim Robbins")
        .has("credits");
}

#[laravel::test]
async fn unknown_title_returns_not_found(app: Application) {
    app.get("/titles/tt0000000").await.assert_not_found();
}
