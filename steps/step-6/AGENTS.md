# Agent instructions

Rust workspace: `api` (Axum) → `domain` (business logic); `cli` talks to `api` over HTTP; both share `contracts` (DTOs).

10. Before you finish: `just check` must be green. A Stop hook enforces this.
12. Do not change lint or tool configuration.
