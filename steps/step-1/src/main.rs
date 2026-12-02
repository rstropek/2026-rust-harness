use std::num::NonZeroI32;

use axum::extract::rejection::JsonRejection;
use axum::http::{StatusCode, header};
use axum::response::{IntoResponse, Response};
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

#[derive(Serialize)]
struct ProblemDetails {
    #[serde(rename = "type")]
    problem_type: String,
    title: String,
    status: u16,
    #[serde(skip_serializing_if = "Option::is_none")]
    detail: Option<String>,
}

enum ApiError {
    InvalidRequest(JsonRejection),
    DivisionByZero,
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (slug, title, status, detail) = match self {
            ApiError::InvalidRequest(rejection) => (
                "invalid-request",
                "Invalid request",
                rejection.status(),
                Some(rejection.body_text()),
            ),
            ApiError::DivisionByZero => (
                "division-by-zero",
                "Division by zero",
                StatusCode::BAD_REQUEST,
                Some("The divisor must not be 0.".to_owned()),
            ),
        };
        let problem = ProblemDetails {
            problem_type: format!("https://divide.example/problems/{slug}"),
            title: title.to_owned(),
            status: status.as_u16(),
            detail,
        };
        (
            status,
            [(header::CONTENT_TYPE, "application/problem+json")],
            Json(problem),
        )
            .into_response()
    }
}

fn divide(dividend: i32, divisor: NonZeroI32) -> i32 {
    dividend / divisor.get()
}

async fn divide_handler(
    payload: Result<Json<DivideRequest>, JsonRejection>,
) -> Result<Json<DivideResponse>, ApiError> {
    let Json(request) = payload.map_err(ApiError::InvalidRequest)?;
    let divisor = NonZeroI32::new(request.divisor).ok_or(ApiError::DivisionByZero)?;
    let quotient = divide(request.dividend, divisor);
    Ok(Json(DivideResponse { quotient }))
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
        assert_eq!(divide(10, NonZeroI32::new(2).unwrap()), 5);
    }
}
