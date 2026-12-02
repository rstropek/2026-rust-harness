use axum::{Json, Router, routing::post};
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
struct DivideRequest {
    dividend: i32,
    divisor: i32,
}

#[derive(Serialize)]
struct DivideResponse {
    quotient: i32,
}

fn divide(dividend: i32, divisor: i32) -> i32 {
    dividend / divisor
}

async fn divide_handler(Json(request): Json<DivideRequest>) -> Json<DivideResponse> {
    let quotient = divide(request.dividend, request.divisor);
    Json(DivideResponse { quotient })
}

#[tokio::main]
async fn main() {
    let app = Router::new().route("/divide", post(divide_handler));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .unwrap();
    println!("Divide API listening on http://127.0.0.1:3000");
    axum::serve(listener, app).await.unwrap();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn divides() {
        assert_eq!(divide(10, 2), 5);
    }
}
