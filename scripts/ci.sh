#!/usr/bin/env bash
# Full CI: format, lint, all tests, licences and advisories of dependencies.
# Needs the toolchain from rust-toolchain.toml (rustup installs it) and cargo-deny.
set -euo pipefail
cd "$(dirname "$0")/.."
if [ -d "$HOME/.cargo/bin" ]; then export PATH="$HOME/.cargo/bin:$PATH"; fi

echo "== toolchain"
rustup show active-toolchain || rustup toolchain install
cargo --version

echo "== fmt"
cargo fmt --all --check

echo "== clippy"
cargo clippy --workspace --all-targets --locked -- -D warnings

echo "== test"
cargo test --workspace --all-targets --locked

echo "== no network code in the dependency tree"
if cargo tree --workspace --locked -e normal --target all --prefix none |
  grep -Ei '^(reqwest|hyper|ureq|curl|tokio|socket2|native-tls|rustls|tungstenite|quinn) '; then
  echo "a network crate got into the tree" >&2
  exit 1
fi

echo "== cargo-deny (licences, sources, RustSec advisories)"
cargo deny --locked check

echo "== ci.sh: all checks passed"
