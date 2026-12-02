//! HTTP layer: maps JSON DTOs to the business logic and errors to RFC 9457.

use std::num::NonZeroI32;
use std::sync::Arc;

use axum::extract::State;
use axum::extract::rejection::JsonRejection;
use axum::http::{StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::routing::post;
use axum::{Json, Router};
use contracts::{DivideRequest, DivideResponse, PROBLEM_JSON, ProblemDetails};
use domain::DivideError;

/// Port to the business logic. Unit tests replace it with a stub.
pub trait Calculator: Send + Sync {
    fn divide(&self, dividend: i32, divisor: NonZeroI32) -> Result<i32, DivideError>;
}

/// Production implementation: delegates to the `domain` crate.
pub struct DomainCalculator;

impl Calculator for DomainCalculator {
    fn divide(&self, dividend: i32, divisor: NonZeroI32) -> Result<i32, DivideError> {
        domain::divide(dividend, divisor)
    }
}

pub fn app(calculator: Arc<dyn Calculator>) -> Router {
    Router::new()
        .route("/divide", post(divide))
        .with_state(calculator)
}

async fn divide(
    State(calculator): State<Arc<dyn Calculator>>,
    payload: Result<Json<DivideRequest>, JsonRejection>,
) -> Result<Json<DivideResponse>, ApiError> {
    let Json(request) = payload.map_err(ApiError::InvalidRequest)?;

    // Parse, don't validate: from here on the type guarantees "not zero".
    let divisor = NonZeroI32::new(request.divisor).ok_or(ApiError::DivisionByZero)?;

    let quotient = calculator.divide(request.dividend, divisor)?;
    Ok(Json(DivideResponse { quotient }))
}

/// Every error leaves the API as `application/problem+json`.
#[derive(Debug)]
pub enum ApiError {
    /// Malformed body or wrong content type; keeps Axum's status code (400, 415, 422).
    InvalidRequest(JsonRejection),
    DivisionByZero,
    Overflow,
}

impl From<DivideError> for ApiError {
    fn from(error: DivideError) -> Self {
        match error {
            DivideError::Overflow => ApiError::Overflow,
        }
    }
}

impl ApiError {
    fn to_problem(&self) -> (StatusCode, ProblemDetails) {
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
            ApiError::Overflow => (
                "overflow",
                "Result out of range",
                StatusCode::UNPROCESSABLE_ENTITY,
                Some(DivideError::Overflow.to_string()),
            ),
        };
        let problem = ProblemDetails {
            problem_type: format!("https://divide.example/problems/{slug}"),
            title: title.to_owned(),
            status: status.as_u16(),
            detail,
        };
        (status, problem)
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, problem) = self.to_problem();
        (
            status,
            [(header::CONTENT_TYPE, PROBLEM_JSON)],
            Json(problem),
        )
            .into_response()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::{Body, to_bytes};
    use axum::http::Request;
    use tower::ServiceExt;

    /// Stub for the business logic: returns a fixed result, regardless of the input.
    struct StubCalculator(Result<i32, DivideError>);

    impl Calculator for StubCalculator {
        fn divide(&self, _: i32, _: NonZeroI32) -> Result<i32, DivideError> {
            self.0
        }
    }

    async fn post_divide(stub: StubCalculator, body: &str) -> (StatusCode, String, String) {
        let request = Request::post("/divide")
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(body.to_owned()))
            .expect("valid request");
        let response = app(Arc::new(stub))
            .oneshot(request)
            .await
            .expect("infallible");
        let status = response.status();
        let content_type = response
            .headers()
            .get(header::CONTENT_TYPE)
            .and_then(|value| value.to_str().ok())
            .unwrap_or_default()
            .to_owned();
        let bytes = to_bytes(response.into_body(), usize::MAX)
            .await
            .expect("readable body");
        (
            status,
            content_type,
            String::from_utf8_lossy(&bytes).into_owned(),
        )
    }

    fn problem(body: &str) -> ProblemDetails {
        serde_json::from_str(body).expect("body is problem+json")
    }

    #[tokio::test]
    async fn returns_quotient_from_business_logic() {
        let (status, _, body) =
            post_divide(StubCalculator(Ok(42)), r#"{"dividend":1,"divisor":1}"#).await;
        assert_eq!(status, StatusCode::OK);
        let response: DivideResponse = serde_json::from_str(&body).expect("DivideResponse");
        assert_eq!(response.quotient, 42);
    }

    #[tokio::test]
    async fn rejects_zero_divisor_before_calling_business_logic() {
        // The stub would return Ok – yet the API answers 400.
        let (status, content_type, body) =
            post_divide(StubCalculator(Ok(42)), r#"{"dividend":1,"divisor":0}"#).await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(content_type, PROBLEM_JSON);
        assert_eq!(
            problem(&body).problem_type,
            "https://divide.example/problems/division-by-zero"
        );
    }

    #[tokio::test]
    async fn maps_overflow_to_problem_details() {
        let (status, content_type, body) = post_divide(
            StubCalculator(Err(DivideError::Overflow)),
            r#"{"dividend":1,"divisor":1}"#,
        )
        .await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(content_type, PROBLEM_JSON);
        assert_eq!(problem(&body).status, 422);
    }

    #[tokio::test]
    async fn maps_invalid_json_to_problem_details() {
        // Wrong type for `dividend`, missing `divisor`: Axum reports 422, we keep that status.
        let (status, content_type, _) =
            post_divide(StubCalculator(Ok(0)), r#"{"dividend":"x"}"#).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(content_type, PROBLEM_JSON);
    }
}
