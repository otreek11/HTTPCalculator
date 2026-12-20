use axum::{
    Router,
    routing::get,
    extract::Query,
};
use serde::Deserialize;

#[derive(Deserialize)]
struct AddParams {
    a: f64,
    b: f64,
}

async fn add(Query(params): Query<AddParams>) -> String {
    format!("{}", params.a + params.b)
}

pub fn router() -> Router {
    Router::new()
        .route("/add", get(add))
}