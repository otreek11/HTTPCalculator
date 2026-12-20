use axum::{
    Router,
    routing::get,
    extract::Query,
};
use serde::Deserialize;

#[derive(Deserialize)]
struct SubtractParams {
    a: f64,
    b: f64,
}

async fn subtract(Query(params): Query<SubtractParams>) -> String {
    format!("{}", params.a - params.b)
}

pub fn router() -> Router {
    Router::new()
        .route("/subtract", get(subtract))
}