use laravel::http::middleware::Throttle;
use laravel::prelude::*;

use crate::http::handlers::kanalizer;

pub fn routes(route: &mut Router) {
    route.get("/", kanalizer::index);

    // 誰でも使える変換フォームなので、連打対策にレート制限を付ける。
    route
        .post("/kanalizer", kanalizer::store)
        .middleware(Throttle::per_minute(60));
    route.post("/kanalizer/clear", kanalizer::clear);

    route.fallback(async || laravel::abort(404));
}
