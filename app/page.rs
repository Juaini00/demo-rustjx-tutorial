use axum::response::Response;
use rustjx::{Metadata, Page};
use serde_json::json;

pub(super) async fn load(page: Page) -> Response {
    let posts = crate::posts::summaries();
    page.render(json!({ "posts": posts }), Metadata::title("Catatan")).await
}
