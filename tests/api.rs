use laravel::testing::prelude::*;

#[laravel::test]
async fn the_api_reports_laravels_version(app: Application) {
    app.get("/api/version")
        .await
        .assert_ok()
        .assert_json(json!({ "laravel": laravel::VERSION }));
}

#[laravel::test]
async fn suggest_matches_titles_and_names(app: Application) {
    app.seed(app::seeders::database).await;

    app.get("/api/suggest?q=shawshank")
        .await
        .assert_ok()
        .assert_json_fragment(json!({ "id": "tt0111161", "label": "The Shawshank Redemption" }));

    app.get("/api/suggest?q=tt0111161")
        .await
        .assert_ok()
        .assert_json_count_at("titles", 1);
}

#[laravel::test]
async fn suggest_requires_a_query(app: Application) {
    app.get("/api/suggest").await.assert_bad_request();
}

#[laravel::test]
async fn api_returns_title_with_credits(app: Application) {
    app.seed(app::seeders::database).await;

    app.get("/api/titles/tt0111161")
        .await
        .assert_ok()
        .assert_json_path("title.primary_title", "The Shawshank Redemption")
        .assert_json_count_at("credits", 3);
}

#[laravel::test]
async fn api_returns_name_with_credits(app: Application) {
    app.seed(app::seeders::database).await;

    app.get("/api/names/nm0000209")
        .await
        .assert_ok()
        .assert_json_path("name.primary_name", "Tim Robbins")
        .assert_json_count_at("credits", 1);
}
