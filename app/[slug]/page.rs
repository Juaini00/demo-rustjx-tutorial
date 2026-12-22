use axum::{extract::Path, response::Response};
use rustjx::{Metadata, Page};
use serde_json::json;

pub(super) async fn load(page: Page, Path(slug): Path<String>) -> Response {
    let Some(post) = crate::posts::find(&slug) else {
        return page.not_found().await;
    };
    page.render(json!({ "post": post }), Metadata::title(post.title)).await
}
