use laravel::prelude::*;
use serde_json::json;

use crate::http::handlers::kanalizer;
use crate::http::middleware::{kanalizer_token::kanalizer_token};

pub fn routes(route: &mut Router) {
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));

    route.post("/kanalizer", kanalizer::convert).middleware(kanalizer_token);
}
