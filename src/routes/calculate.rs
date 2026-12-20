use axum::{
    Router,
    routing::post,
    extract::Json,
    http::StatusCode,
};

use serde::Deserialize;

#[derive(Deserialize)]
struct CalculatorParams {
    operation: String,
    x: f64,
    y: f64,
}



async fn calculate(
    Json(params): Json<CalculatorParams>
) -> Result<String, (StatusCode, String)> {
    let result = match params.operation.as_str() {
        "add" => (params.x + params.y).to_string(),
        "subtract" => (params.x - params.y).to_string(),
        
        _ => return Err((
            StatusCode::BAD_REQUEST,
            "Operation not allowed!".into()
        )),
    };

    Ok(result.to_string())
}
pub fn router() -> Router {
    Router::new()
        .route("/calculate", post(calculate))
}