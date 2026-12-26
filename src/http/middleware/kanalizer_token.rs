use laravel::http::{Next, Request, Response, middleware};
use crate::config::services::Kanalizer;

#[middleware]
pub async fn kanalizer_token(request: Request, next: Next) -> laravel::Result<Response> {
    let token = &laravel::config().section::<Kanalizer>().token.to_owned();

    if !token.is_none() && request.bearer_token() != token.as_deref() {
        laravel::abort!(403);
    }

    Ok(next.run(request).await)
}
