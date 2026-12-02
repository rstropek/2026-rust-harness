use std::sync::Arc;

use api::{DomainCalculator, app};

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let address = std::env::var("DIVIDE_API_ADDR").unwrap_or_else(|_| "127.0.0.1:3000".to_owned());
    let listener = tokio::net::TcpListener::bind(&address).await?;
    println!("Divide API listening on http://{address}");
    axum::serve(listener, app(Arc::new(DomainCalculator))).await
}
