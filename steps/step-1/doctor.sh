#!/usr/bin/env bash
# Workshop setup check. Run it once before step 0: ./doctor.sh
failed=0

need() {
  if command -v "$1" >/dev/null 2>&1; then
    echo "ok       $1"
  else
    echo "MISSING  $1 ($2)"
    failed=1
  fi
}

need git        "https://git-scm.com"
need curl       "used by the demos and by the end-to-end tests"
need rustup     "https://rustup.rs"
need just       "cargo install just"
need cargo-deny "cargo install cargo-deny"

# The toolchain pinned in rust-toolchain.toml, with Clippy and rustfmt
if cargo clippy --version >/dev/null 2>&1 && cargo fmt --version >/dev/null 2>&1; then
  echo "ok       $(rustc --version)"
else
  echo "MISSING  pinned toolchain (run: rustup toolchain install)"
  failed=1
fi

for port in 3000 3917; do
  if curl -s -o /dev/null "http://127.0.0.1:$port"; then
    echo "IN USE   port $port (stop whatever is listening there)"
    failed=1
  else
    echo "ok       port $port is free"
  fi
done

exit $failed
