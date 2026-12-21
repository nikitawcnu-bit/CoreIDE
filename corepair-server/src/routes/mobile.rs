use axum::response::Html;

const MOBILE_HTML: &str = include_str!("../../static/mobile.html");

pub async fn mobile_page() -> Html<&'static str> {
    Html(MOBILE_HTML)
}
