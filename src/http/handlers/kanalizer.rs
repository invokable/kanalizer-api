use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::invalid;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::config::services::Kanalizer;

/// セッションに変換履歴を保存するときのキー。
const HISTORY_KEY: &str = "kanalizer_history";

/// 履歴に残す最大件数。セッションはcookieに保存されるため、少なめに抑える。
const HISTORY_LIMIT: usize = 10;

#[laravel::input]
#[validate(anyone)]
pub struct Input {
    // kanalizerが受け付けるのは小文字a-zのみなので、先に小文字化する。
    #[transform(lowercase)]
    #[validate(
        required.message("英単語を入力してください。"),
        max_length(100).message("英単語は:max文字以内で入力してください。"),
        label = "英単語"
    )]
    text: String,
}

/// 変換履歴の1件分。入力した英単語（小文字化済み）と変換後のカタカナ。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoryEntry {
    pub text: String,
    pub converted: String,
}

/// トップページ。変換フォームと、これまでの変換履歴を表示する。
pub async fn index(session: Session) -> Page {
    // トークン未設定でAPIが誰でも使えるときだけ、APIの案内を表示する。
    let api_open = laravel::config().section::<Kanalizer>().token.is_none();

    inertia::render(
        "Kanalizer",
        props! {
            history => history(&session),
            apiOpen => api_open,
        },
    )
}

/// Webフォームからの変換。結果を履歴の先頭に追加してトップページへ戻る。
pub async fn store(session: Session, Valid(input): Valid<Input>) -> laravel::Result<Redirect> {
    let converted = match kanalizer::convert(&input.text).perform() {
        Ok(converted) => converted,
        Err(kanalizer::Error::InvalidChars { .. }) => {
            invalid!(text => "英字以外の文字が含まれています。英単語を1つだけ入力してください。")
        }
        Err(_) => invalid!(text => "変換できませんでした。別の単語で試してください。"),
    };

    let mut history = history(&session);
    // 同じ単語を再変換したときは、重複させず先頭へ移動する。
    history.retain(|entry| entry.text != input.text);
    history.insert(
        0,
        HistoryEntry {
            text: input.text,
            converted,
        },
    );
    history.truncate(HISTORY_LIMIT);
    session.put(HISTORY_KEY, &history);

    Ok(redirect!(super::kanalizer::index))
}

/// 変換履歴を消す。
pub async fn clear(session: Session) -> laravel::Result<Redirect> {
    session.forget(HISTORY_KEY);

    Ok(redirect!(super::kanalizer::index))
}

/// APIからの変換。JSONで結果を返す。
pub async fn convert(Valid(input): Valid<Input>) -> laravel::Result<Json<Value>> {
    // クレート側のconvert()はモデルを共有する。Kanalizer::new()を
    // リクエストごとに作ると、モデルの重みを毎回作り直してしまう。
    match kanalizer::convert(&input.text).perform() {
        Ok(text) => Ok(Json(json!({ "text": text }))),
        Err(error) => laravel::abort!(StatusCode::BAD_REQUEST, error.to_string()),
    }
}

fn history(session: &Session) -> Vec<HistoryEntry> {
    session.get::<Vec<HistoryEntry>>(HISTORY_KEY).unwrap_or_default()
}
