# Agent instructions

1. Never divide by zero. Validate the divisor first.
2. Return all errors as RFC 9457 problem details (application/problem+json).
3. Never use unwrap().
4. Handle integer overflow.
5. Use tokio::time::sleep, not std::thread::sleep.
6. Every #[allow] needs a comment that explains why.
7. Keep the business logic free of axum types.
8. API and CLI must use the same JSON structures.
9. Write tests for edge cases.
10. Always run cargo fmt, cargo clippy and cargo test before you finish.
11. Do not finish while anything is red.
12. Do not change lint or tool configuration.
