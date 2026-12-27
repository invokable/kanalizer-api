use laravel::testing::prelude::*;

fn app_with_token() -> Application {
    app::testing::configure()
        .with_env("KANALIZER_TOKEN", "test-token")
        .create()
}

fn app_without_token() -> Application {
    app::testing::configure().with_env("KANALIZER_TOKEN", "").create()
}

#[laravel::test(app = app_without_token)]
async fn converts_an_english_word_to_katakana(app: Application) {
    app.post("/api/kanalizer")
        .json(json!({ "text": "kanalizer" }))
        .await
        .assert_ok()
        .assert_json(json!({ "text": "カナライザー" }));
}

#[laravel::test(app = app_without_token)]
async fn uppercase_letters_are_normalized(app: Application) {
    app.post("/api/kanalizer")
        .json(json!({ "text": "Kanalizer" }))
        .await
        .assert_ok()
        .assert_json(json!({ "text": "カナライザー" }));
}

#[laravel::test(app = app_without_token)]
async fn text_with_invalid_characters_is_rejected(app: Application) {
    app.post("/api/kanalizer")
        .json(json!({ "text": "hello world" }))
        .await
        .assert_bad_request();

    app.post("/api/kanalizer")
        .json(json!({ "text": "hello!" }))
        .await
        .assert_bad_request();
}

#[laravel::test(app = app_without_token)]
async fn empty_or_missing_text_fails_validation(app: Application) {
    app.post("/api/kanalizer")
        .json(json!({ "text": "" }))
        .await
        .assert_status(422)
        .assert_invalid(&["text"]);

    app.post("/api/kanalizer")
        .json(json!({}))
        .await
        .assert_status(422)
        .assert_invalid(&["text"]);
}

#[laravel::test(app = app_without_token)]
async fn overly_long_text_fails_validation(app: Application) {
    app.post("/api/kanalizer")
        .json(json!({ "text": "a".repeat(101) }))
        .await
        .assert_status(422)
        .assert_invalid(&["text"]);
}

#[laravel::test(app = app_with_token)]
async fn bearer_token_is_required_when_configured(app: Application) {
    app.post("/api/kanalizer")
        .json(json!({ "text": "kanalizer" }))
        .await
        .assert_unauthorized();

    app.post("/api/kanalizer")
        .token("wrong-token")
        .json(json!({ "text": "kanalizer" }))
        .await
        .assert_unauthorized();

    app.post("/api/kanalizer")
        .token("test-token")
        .json(json!({ "text": "kanalizer" }))
        .await
        .assert_ok()
        .assert_json(json!({ "text": "カナライザー" }));
}
