#!/usr/bin/env bash
# Stop hook: the agent may only finish its turn when `just check` is green.
# Docs: https://code.claude.com/docs/en/hooks
cd "$CLAUDE_PROJECT_DIR"

# What a tool can fix deterministically, the tool fixes – no agent round needed.
cargo fmt --all

if ! output=$(just check 2>&1); then
  echo "QA failed. Fix the problems below, then run 'just check' again." >&2
  echo "$output" | tail -n 40 >&2
  exit 2 # exit code 2 = block stopping; stderr goes back to the agent
fi
