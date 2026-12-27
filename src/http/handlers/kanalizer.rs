use laravel::prelude::*;
use serde_json::{Value, json};

#[laravel::input]
#[validate(anyone)]
pub struct Input {
    // kanalizer only accepts lowercase a-z, so normalize casing up front.
    #[transform(lowercase)]
    #[validate(required, max_length(100))]
    text: String,
}

pub async fn convert(Valid(input): Valid<Input>) -> laravel::Result<Json<Value>> {
    // Use the crate-level convert(), which reuses a shared model instance.
    // Kanalizer::new() would rebuild every model weight on each request.
    match kanalizer::convert(&input.text).perform() {
        Ok(text) => Ok(Json(json!({ "text": text }))),
        Err(error) => laravel::abort!(StatusCode::BAD_REQUEST, error.to_string()),
    }
}
