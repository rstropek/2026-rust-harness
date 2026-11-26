//! CLI client for the Divide API.

use std::process::ExitCode;

use clap::Parser;
use contracts::{DivideRequest, DivideResponse, ProblemDetails};

/// Divides two integers using the Divide API.
#[derive(Debug, Parser)]
#[command(version, allow_negative_numbers = true)]
struct Args {
    dividend: i32,
    divisor: i32,
    /// Base URL of the API.
    #[arg(long, env = "DIVIDE_API_URL", default_value = "http://127.0.0.1:3000")]
    api_url: String,
}

#[tokio::main]
async fn main() -> ExitCode {
    let args = Args::parse();
    match run(&args).await {
        Ok(quotient) => {
            println!("{quotient}");
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("Error: {message}");
            ExitCode::FAILURE
        }
    }
}

async fn run(args: &Args) -> Result<i32, String> {
    let response = reqwest::Client::new()
        .post(format!("{}/divide", args.api_url))
        .json(&DivideRequest {
            dividend: args.dividend,
            divisor: args.divisor,
        })
        .send()
        .await
        .map_err(|error| format!("API not reachable: {error}"))?;

    if response.status().is_success() {
        let body: DivideResponse = response.json().await.map_err(|error| error.to_string())?;
        Ok(body.quotient)
    } else {
        let problem: ProblemDetails = response.json().await.map_err(|error| error.to_string())?;
        Err(format!(
            "{} ({})",
            problem.title,
            problem.detail.unwrap_or_default()
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(args: &[&str]) -> Result<Args, clap::Error> {
        Args::try_parse_from(std::iter::once("divide").chain(args.iter().copied()))
    }

    #[test]
    fn parses_operands() {
        let args = parse(&["10", "3"]).expect("valid arguments");
        assert_eq!((args.dividend, args.divisor), (10, 3));
    }

    #[test]
    fn accepts_negative_numbers() {
        // Without `allow_negative_numbers`, clap would treat "-7" as an unknown flag.
        let args = parse(&["-7", "-2"]).expect("valid arguments");
        assert_eq!((args.dividend, args.divisor), (-7, -2));
    }

    #[test]
    fn rejects_non_numbers() {
        assert!(parse(&["ten", "3"]).is_err());
    }

    #[test]
    fn rejects_values_outside_i32() {
        assert!(parse(&["3000000000", "1"]).is_err());
    }

    #[test]
    fn requires_both_operands() {
        assert!(parse(&["10"]).is_err());
    }

    #[test]
    fn accepts_api_url() {
        let args =
            parse(&["1", "1", "--api-url", "http://localhost:8080"]).expect("valid arguments");
        assert_eq!(args.api_url, "http://localhost:8080");
    }
}
