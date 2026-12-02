# Agent instructions

Rust workspace: `api` (Axum) → `domain` (business logic); `cli` talks to `api` over HTTP; both share `contracts` (DTOs).

10. Always run cargo fmt, cargo clippy and cargo test before you finish.
11. Do not finish while anything is red.
12. Do not change lint or tool configuration.
