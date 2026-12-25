use axum::http::header;
use axum::response::{Html, IntoResponse};

const MOBILE_HTML: &str = include_str!("../../static/mobile.html");

/// Serves the embedded mobile pairing UI.
/// No user input is accepted; response is static and marked no-store.
pub async fn mobile_page() -> impl IntoResponse {
    (
        [
            (header::CACHE_CONTROL, "no-store, no-cache, must-revalidate"),
            (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
        ],
        Html(MOBILE_HTML),
    )
}
