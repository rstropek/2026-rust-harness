use std::process::ExitCode;

use clap::Parser;
use serde_json::{Value, json};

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
        .json(&json!({ "dividend": args.dividend, "divisor": args.divisor }))
        .send()
        .await
        .map_err(|error| format!("API not reachable: {error}"))?;
    let success = response.status().is_success();
    let body: Value = response.json().await.map_err(|error| error.to_string())?;
    if success {
        body["quotient"]
            .as_i64()
            .and_then(|q| i32::try_from(q).ok())
            .ok_or_else(|| "invalid response".to_owned())
    } else {
        Err(format!(
            "{} ({})",
            body["title"].as_str().unwrap_or_default(),
            body["detail"].as_str().unwrap_or_default()
        ))
    }
}
