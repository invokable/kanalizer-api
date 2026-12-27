use crate::config::services::Kanalizer;
use laravel::http::{Next, Request, Response, middleware};

#[middleware]
pub async fn kanalizer_token(request: Request, next: Next) -> laravel::Result<Response> {
    let configured = laravel::config().section::<Kanalizer>().token.clone();

    // Without KANALIZER_TOKEN the endpoint is open. When it is set, a
    // matching Bearer token is required; an empty or whitespace-only value
    // counts as misconfiguration and rejects everyone instead of opening up.
    if let Some(token) = configured {
        let token = token.trim();
        let authorized = !token.is_empty()
            && request
                .bearer_token()
                .is_some_and(|presented| constant_time_eq(presented.as_bytes(), token.as_bytes()));
        if !authorized {
            laravel::abort!(401);
        }
    }

    Ok(next.run(request).await)
}

fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    a.iter().zip(b).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}
