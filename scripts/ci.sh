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

echo "== no network code in the program"
# winit pulls tokio only into builds for the browser, which this app does not have.
for target in x86_64-pc-windows-msvc x86_64-unknown-linux-gnu; do
  # On a line of its own: a failure of cargo tree has to stop the script.
  tree=$(cargo tree --workspace --locked -e normal --target "$target" --prefix none)
  if grep -Ei '^(reqwest|hyper|ureq|curl|tokio|socket2|native-tls|rustls|tungstenite|quinn) ' <<<"$tree"; then
    echo "a network crate got into the tree of $target" >&2
    exit 1
  fi
done

if git grep -nE 'std::net|TcpStream|UdpSocket' -- 'crates/*.rs'; then
  echo "network code in the sources" >&2
  exit 1
fi

echo "== licences shown by the program are those of its libraries"
cargo fetch --locked
node scripts/licences.mjs --check

echo "== cargo-deny (licences, sources, RustSec advisories)"
cargo deny --locked check

echo "== ci.sh: all checks passed"
