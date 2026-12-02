use std::process::ExitCode;

use clap::Parser;
use contracts::{DivideRequest, DivideResponse, ProblemDetails};

/// Divides two integers using the Divide API.
#[derive(Parser)]
#[command(allow_negative_numbers = true)]
struct Args {
    dividend: i32,
    divisor: i32,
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
        .post("http://127.0.0.1:3000/divide")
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
