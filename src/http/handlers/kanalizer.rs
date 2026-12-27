use laravel::prelude::*;
use serde_json::{Value, json};

#[laravel::input]
#[validate(anyone)]
pub struct Input {
    #[validate(required)]
    text: String,
}

pub async fn convert(request: Request) -> laravel::Result<Json<Value>> {
    let input: Input = request.json()?;

    let kanalizer = kanalizer::Kanalizer::new();

    let output = kanalizer.convert(&*input.text, &Default::default());

    if output.is_err() {
        laravel::abort!(StatusCode::BAD_REQUEST, output.err().unwrap().to_string());
    }

    Ok(Json(json!({
        "text": output.ok().unwrap().to_string(),
    })))
}
