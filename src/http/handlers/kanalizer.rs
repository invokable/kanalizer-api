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

/// 履歴をJSONにしたときの目安の上限（バイト）。cookieの4KB制限に収めるため、
/// 文章の履歴で膨らんだ場合は古いものから落とす。最新の1件は必ず残す。
const HISTORY_BYTE_LIMIT: usize = 3000;

/// API用の入力。文章をそのまま受け付け、区切り（空白・句読点・改行など）は
/// 変換時にそのまま残す。PHPからの呼び出しを想定し、Webフォームより長めに許す。
#[laravel::input]
#[validate(anyone)]
pub struct ApiInput {
    #[validate(
        required.message("英文を入力してください。"),
        max_length(1000).message("英文は:max文字以内で入力してください。"),
        label = "英文"
    )]
    text: String,
}

/// Webフォーム用の入力。文章をそのまま受け付ける。
/// 区切り（空白・句読点・改行など）は変換時にそのまま残す。
#[laravel::input]
#[validate(anyone)]
pub struct WebInput {
    #[validate(
        required.message("英文を入力してください。"),
        max_length(500).message("英文は:max文字以内で入力してください。"),
        label = "英文"
    )]
    text: String,
}

/// 変換履歴の1件分。入力した英単語・英文と変換後のカタカナ。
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
pub async fn store(session: Session, Valid(input): Valid<WebInput>) -> laravel::Result<Redirect> {
    let converted = match convert_sentence(&input.text) {
        Ok(Some(converted)) => converted,
        Ok(None) => invalid!(text => "英字を含む英文を入力してください。"),
        Err(_) => invalid!(text => "変換できませんでした。別の文章で試してください。"),
    };

    let mut history = history(&session);
    // 同じ入力を再変換したときは、重複させず先頭へ移動する。
    history.retain(|entry| entry.text != input.text);
    history.insert(
        0,
        HistoryEntry {
            text: input.text,
            converted,
        },
    );
    history.truncate(HISTORY_LIMIT);
    trim_history(&mut history);
    session.put(HISTORY_KEY, &history);

    Ok(redirect!(super::kanalizer::index))
}

/// 文章を単語ごとに変換する。英字の連続だけを小文字化してkanalizerに渡し、
/// 空白・句読点・改行などの区切りはそのまま残す。
/// 英字が1つもなければ `Ok(None)`。
fn convert_sentence(text: &str) -> Result<Option<String>, kanalizer::Error> {
    let mut converted = String::with_capacity(text.len());
    let mut word = String::new();
    let mut found = false;

    for ch in text.chars() {
        if ch.is_ascii_alphabetic() {
            word.push(ch.to_ascii_lowercase());
            continue;
        }
        if !word.is_empty() {
            converted.push_str(&kanalizer::convert(&word).perform()?);
            word.clear();
            found = true;
        }
        converted.push(ch);
    }
    if !word.is_empty() {
        converted.push_str(&kanalizer::convert(&word).perform()?);
        found = true;
    }

    Ok(found.then_some(converted))
}

/// 履歴がcookieに収まるよう、古いものから落とす。最新の1件は必ず残す。
fn trim_history(history: &mut Vec<HistoryEntry>) {
    while history.len() > 1 && serde_json::to_string(history).is_ok_and(|json| json.len() > HISTORY_BYTE_LIMIT) {
        history.pop();
    }
}

/// 変換履歴を消す。
pub async fn clear(session: Session) -> laravel::Result<Redirect> {
    session.forget(HISTORY_KEY);

    Ok(redirect!(super::kanalizer::index))
}

/// APIからの変換。JSONで結果を返す。
pub async fn convert(Valid(input): Valid<ApiInput>) -> laravel::Result<Json<Value>> {
    match convert_sentence(&input.text) {
        Ok(Some(text)) => Ok(Json(json!({ "text": text }))),
        Ok(None) => laravel::abort!(StatusCode::BAD_REQUEST, "英字を含む英文を入力してください。".to_owned()),
        Err(error) => laravel::abort!(StatusCode::BAD_REQUEST, error.to_string()),
    }
}

fn history(session: &Session) -> Vec<HistoryEntry> {
    session.get::<Vec<HistoryEntry>>(HISTORY_KEY).unwrap_or_default()
}
