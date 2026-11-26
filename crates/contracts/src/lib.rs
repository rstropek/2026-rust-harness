//! DTOs: the JSON contract between API and CLI.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DivideRequest {
    pub dividend: i32,
    /// Plain `i32` on the wire: JSON can contain a zero, so the API has to validate it.
    pub divisor: i32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DivideResponse {
    pub quotient: i32,
}

/// Media type for error responses (RFC 9457).
pub const PROBLEM_JSON: &str = "application/problem+json";

/// Problem Details for HTTP APIs (RFC 9457), reduced to the standard members.
/// Spec: https://www.rfc-editor.org/rfc/rfc9457
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProblemDetails {
    /// URI that identifies the problem type.
    #[serde(rename = "type")]
    pub problem_type: String,
    pub title: String,
    pub status: u16,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
}
