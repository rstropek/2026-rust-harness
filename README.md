# Harness Engineering with Rust

Sample code and slides for the talk *"Harness Engineering: Warum Rust die perfekte Sprache für agentische Entwicklung ist"* (betterCode() Rust 2026).

Deliberately minimal: each concept shows one setting and links to the full documentation. This is not a project template.

| Path | Content |
|---|---|
| `crates/` | `domain` (business logic), `contracts` (DTOs), `api` (Axum), `cli` (client) |
| `Cargo.toml`, `clippy.toml` | Lints |
| `deny.toml` | Architecture rule (cargo-deny) |
| `justfile` | QA entry point: `just check`, `just ci` |
| `.claude/` | Stop hook that keeps the agent working until `just check` is green |
| `.github/` | CI workflow and CODEOWNERS |
| `.tours/` | CodeTours for the talk (German) |
| `slides/` | Slidev deck (German): `cd slides && npm install && npm run dev` |
| `storyboard.md` | Workshop storyboard: from a poor start to this state in seven steps |
| `steps/` | One self-contained project per storyboard step, see `steps/README.md` |

Prerequisites: Rust via rustup (the toolchain is pinned in `rust-toolchain.toml`), [just](https://just.systems), [cargo-deny](https://github.com/EmbarkStudios/cargo-deny), curl.
