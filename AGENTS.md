# Agent instructions

Rust workspace: `api` (Axum) → `domain` (business logic); `cli` talks to `api` over HTTP; both share `contracts` (DTOs).

- Before you finish: `just check` must be green. A Stop hook enforces this.
- Lint, architecture and test rules live in code (`Cargo.toml`, `clippy.toml`, `deny.toml`), not here.
  If a rule blocks you, fix the code. Do not weaken the rule; changes to those files need a human review.
