# QA entry point for humans, agents and CI. Manual: https://just.systems/man/en/
set shell := ["bash", "-euo", "pipefail", "-c"]

e2e_addr := "127.0.0.1:3917"

# Fast QA: what the agent must keep green (Stop hook)
check: fmt lint arch test

# Full QA including end-to-end tests (CI)
ci: check e2e

# Formatting
fmt:
    cargo fmt --all --check

# Clippy with the workspace lints; warnings fail the build
lint:
    cargo clippy --workspace --all-targets --quiet -- -D warnings

# Architecture rules (deny.toml)
arch:
    cargo deny --log-level error check bans

# Unit and property tests
test:
    cargo test --workspace --quiet

# Start the real API, run the CLI end-to-end tests against it
e2e:
    #!/usr/bin/env bash
    set -euo pipefail
    cargo build --quiet --package api
    if curl -s -o /dev/null http://{{e2e_addr}}; then echo "{{e2e_addr}} is already in use" >&2; exit 1; fi
    DIVIDE_API_ADDR={{e2e_addr}} cargo run --quiet --package api &
    api_pid=$!
    trap 'kill $api_pid' EXIT
    timeout 5 bash -c 'until curl -s -o /dev/null http://{{e2e_addr}}; do sleep 0.1; done'
    DIVIDE_API_URL=http://{{e2e_addr}} cargo test --quiet --package cli --test e2e -- --ignored
