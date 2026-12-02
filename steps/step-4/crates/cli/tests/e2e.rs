//! End-to-end: real CLI binary against a real API process.
//! `just e2e` starts the API and runs these tests; plain `cargo test` skips them.

use std::process::{Command, Output};

fn divide(args: &[&str]) -> Output {
    let api_url = std::env::var("DIVIDE_API_URL").expect("DIVIDE_API_URL is set by `just e2e`");
    Command::new(env!("CARGO_BIN_EXE_divide"))
        .args(args)
        .env("DIVIDE_API_URL", api_url)
        .output()
        .expect("CLI binary runs")
}

#[test]
#[ignore = "needs a running API, use `just e2e`"]
fn divides_via_api() {
    let output = divide(&["10", "3"]);
    assert!(output.status.success());
    assert_eq!(String::from_utf8_lossy(&output.stdout).trim(), "3");
}

#[test]
#[ignore = "needs a running API, use `just e2e`"]
fn reports_division_by_zero_from_problem_details() {
    let output = divide(&["10", "0"]);
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("Division by zero"));
}

#[test]
#[ignore = "needs a running API, use `just e2e`"]
fn reports_overflow_from_problem_details() {
    let output = divide(&["--", "-2147483648", "-1"]);
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("Result out of range"));
}
