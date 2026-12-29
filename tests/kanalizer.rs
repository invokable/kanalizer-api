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
async fn converts_a_sentence_keeping_the_separators(app: Application) {
    app.post("/api/kanalizer")
        .json(json!({ "text": "Kanalizer, KANALIZER!\nKanalizer 2026." }))
        .await
        .assert_ok()
        .assert_json(json!({ "text": "カナライザー, カナライザー!\nカナライザー 2026." }));

    // 日本語や数字はそのまま残る。
    app.post("/api/kanalizer")
        .json(json!({ "text": "kanalizerは便利です" }))
        .await
        .assert_ok()
        .assert_json(json!({ "text": "カナライザーは便利です" }));
}

#[laravel::test(app = app_without_token)]
async fn text_without_letters_is_returned_as_is(app: Application) {
    app.post("/api/kanalizer")
        .json(json!({ "text": "123 !!!" }))
        .await
        .assert_ok()
        .assert_json(json!({ "text": "123 !!!" }));
}

#[laravel::test(app = app_without_token)]
async fn cors_is_not_enabled(app: Application) {
    // PHPからの呼び出しだけを想定しているため、CORSヘッダーは返さない。
    app.post("/api/kanalizer")
        .header("origin", "https://example.com")
        .json(json!({ "text": "kanalizer" }))
        .await
        .assert_ok()
        .assert_header_missing("access-control-allow-origin");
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
        .json(json!({ "text": "a".repeat(1001) }))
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

#[laravel::test(app = app_without_token)]
async fn the_top_page_shows_the_converter(app: Application) {
    app.get("/")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Kanalizer")
        .has_count("history", 0)
        .equals("apiOpen", true);
}

#[laravel::test(app = app_with_token)]
async fn the_api_note_is_hidden_when_a_token_is_configured(app: Application) {
    app.get("/")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Kanalizer")
        .equals("apiOpen", false);
}

#[laravel::test]
async fn converting_a_word_adds_it_to_the_history(app: Application) {
    let response = app.post("/kanalizer").from("/").form([("text", "Kanalizer")]).await;
    response.assert_redirect_to("/");

    app.get("/")
        .with_cookies_from(&response)
        .await
        .assert_inertia()
        .component("Kanalizer")
        .has_count("history", 1)
        .equals("history.0.text", "Kanalizer")
        .equals("history.0.converted", "カナライザー");
}

#[laravel::test]
async fn converting_a_sentence_keeps_the_separators(app: Application) {
    let response = app
        .post("/kanalizer")
        .from("/")
        .form([("text", "Kanalizer, KANALIZER!\nKanalizer 2026.")])
        .await;
    response.assert_redirect_to("/");

    app.get("/")
        .with_cookies_from(&response)
        .await
        .assert_inertia()
        .component("Kanalizer")
        .has_count("history", 1)
        .equals("history.0.text", "Kanalizer, KANALIZER!\nKanalizer 2026.")
        .equals("history.0.converted", "カナライザー, カナライザー!\nカナライザー 2026.");
}

#[laravel::test]
async fn invalid_input_redirects_back_with_an_error(app: Application) {
    // 英字が1つもない入力は変換できない。
    app.post("/kanalizer")
        .from("/")
        .form([("text", "123 !!!")])
        .await
        .assert_redirect_back_with_errors(&["text"]);

    app.post("/kanalizer")
        .from("/")
        .form([("text", "")])
        .await
        .assert_redirect_back_with_errors(&["text"]);
}

#[laravel::test]
async fn the_history_is_capped_and_deduplicated(app: Application) {
    use app::http::handlers::kanalizer::HistoryEntry;

    let seeded: Vec<_> = (0..10)
        .map(|i| json!({ "text": format!("word{i}"), "converted": "ワード" }))
        .collect();

    app.post("/kanalizer")
        .from("/")
        .with_session(json!({ "kanalizer_history": seeded }))
        .form([("text", "kanalizer")])
        .await
        .assert_redirect_to("/")
        .assert_session_where("kanalizer_history", |history: Vec<HistoryEntry>| {
            history.len() == 10 && history[0].text == "kanalizer"
        });

    app.post("/kanalizer")
        .from("/")
        .with_session(json!({
            "kanalizer_history": [
                { "text": "hello", "converted": "ヘロー" },
                { "text": "kanalizer", "converted": "カナライザー" },
            ]
        }))
        .form([("text", "kanalizer")])
        .await
        .assert_redirect_to("/")
        .assert_session_where("kanalizer_history", |history: Vec<HistoryEntry>| {
            history.len() == 2 && history[0].text == "kanalizer"
        });
}

#[laravel::test]
async fn the_history_can_be_cleared(app: Application) {
    app.post("/kanalizer/clear")
        .from("/")
        .with_session(json!({
            "kanalizer_history": [
                { "text": "kanalizer", "converted": "カナライザー" },
            ]
        }))
        .await
        .assert_redirect_to("/")
        .assert_session_missing("kanalizer_history");
}
