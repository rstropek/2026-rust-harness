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
async fn main() {
    let args = Args::parse();
    let response = reqwest::Client::new()
        .post("http://127.0.0.1:3000/divide")
        .json(&json!({ "dividend": args.dividend, "divisor": args.divisor }))
        .send()
        .await
        .unwrap();
    let body: Value = response.json().await.unwrap();
    println!("{}", body["quotient"]);
}
