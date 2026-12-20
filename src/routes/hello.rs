use axum::{
    Router,
    routing::get
};

async fn hello() -> &'static str {
    "Hello World!"
}

pub fn router() -> Router {
    Router::new()
        .route("/hello", get(hello))
}