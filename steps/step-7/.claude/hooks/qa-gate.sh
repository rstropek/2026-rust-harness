#!/usr/bin/env bash
# Stop hook: the agent may only finish its turn when `just check` is green.
# Docs: https://code.claude.com/docs/en/hooks
#
# Exit codes: 0 = the agent may stop
#             2 = blocked; stderr goes back to the agent
#             1 = the gate itself is broken; stderr goes to the human, the agent may stop
cd "$CLAUDE_PROJECT_DIR" || exit 1

# A broken harness is not the agent's bug. The agent cannot repair it, and blocking
# would only push it towards working around the gate. Tell the human instead.
for tool in cargo just cargo-deny; do
  if ! command -v "$tool" >/dev/null; then
    echo "QA gate did not run: '$tool' is not installed. The code is unchecked." >&2
    exit 1
  fi
done

# What a tool can fix deterministically, the tool fixes – no agent round needed.
cargo fmt --all

# Nothing changed since the last green run (the agent only answered a question)?
# Then there is nothing to check. The fingerprint is a tree hash of all files that
# git does not ignore, so a commit in between does not hide a change.
green="$(git rev-parse --absolute-git-dir 2>/dev/null)/qa-gate-green"
tree=$(export GIT_INDEX_FILE="$green.index" && git add --all 2>/dev/null && git write-tree 2>/dev/null)
if [ -n "$tree" ] && [ "$tree" = "$(cat "$green" 2>/dev/null)" ]; then
  exit 0
fi

if ! output=$(just check 2>&1); then
  echo "QA failed. Fix the problems below, then run 'just check' again." >&2
  # The first error is usually the cause and the later ones follow from it, so show
  # the top. The last lines name the recipe that failed.
  lines=$(wc -l <<<"$output")
  if [ "$lines" -le 60 ]; then
    echo "$output" >&2
  else
    {
      head -n 50 <<<"$output"
      echo "… $((lines - 55)) lines left out; run 'just check' to see all of them …"
      tail -n 5 <<<"$output"
    } >&2
  fi
  exit 2
fi

if [ -n "$tree" ]; then
  echo "$tree" >"$green"
fi
