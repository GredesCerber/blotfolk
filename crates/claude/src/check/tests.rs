use super::is_check;

const CHECKS: &[&str] = &[
    "cargo test",
    "cargo t -p oven",
    "cargo +nightly clippy --all-targets -- -D warnings",
    "cargo --color never test",
    "cargo --manifest-path run/Cargo.toml build",
    "cargo nextest run",
    "cargo fmt --all -- --check || true; cargo fmt --check",
    "RUST_LOG=debug cargo test",
    "cd oven && cargo test 2>&1 | tail -20",
    "cargo test>log.txt",
    "cargo check\n",
    "timeout 300 cargo build",
    "sudo -E time cargo test",
    "npm test",
    "npm t",
    "npm run lint",
    "npm run test:unit -- --watch=false",
    "npm --prefix web run build",
    "npm -w web test",
    "npm run type-check",
    "pnpm -r build",
    "pnpm --filter web typecheck",
    "pnpm exec tsc --noEmit",
    "pnpm vitest run",
    "yarn lint",
    "yarn run test",
    "bun test",
    "npx tsc --noEmit",
    "npx --yes eslint .",
    "npx playwright test tests/menu.spec.ts",
    "vitest run",
    "node_modules/.bin/jest --ci",
    r".\node_modules\.bin\eslint.cmd src",
    "node node_modules/jest/bin/jest.js",
    "node --test",
    "pytest -q tests",
    "python -m pytest -x",
    "python3 -m unittest",
    "py -3 -m mypy oven",
    "python manage.py test",
    "python run_tests.py",
    "uv run pytest",
    "uv run --with pytest python -m pytest",
    "poetry run ruff check .",
    "ruff format --check",
    "mypy oven",
    "tsc -b",
    "eslint . --max-warnings 0",
    "prettier --check .",
    "go test ./...",
    "go vet ./... && go build ./...",
    "make",
    "make test",
    "make -C web -j8 lint",
    "dotnet test",
    "dotnet build oven.sln",
    "./gradlew :app:testDebugUnitTest",
    "gradle build",
    "./mvnw -q verify",
    "cmake --build out",
    "pwsh -File scripts/check.ps1",
    "pwsh -NoProfile -ExecutionPolicy Bypass -File C:/code/oven/scripts/check.ps1 -Fast",
    r"& 'C:\code\oven\scripts\check.ps1'",
    r"powershell -Command 'npm run build'",
    "./scripts/ci.sh",
    "bash scripts/ci.sh",
    "bash -lc 'cd oven && cargo test'",
    r#"wsl -d Ubuntu -- bash -lc "cargo clippy""#,
    "cmd /c npm test",
    "if cargo test; then echo ok; fi",
    "$out = cargo test 2>&1; $out | Select-Object -Last 5",
    "$env:CI = '1'; npm run build",
    "out=$(cargo test 2>&1)",
    "for i in 1 2 3; do cargo test; done",
    "(cd web && npm test)",
    "cat <<'EOF' > notes.txt\nnothing here\nEOF\ncargo test",
    "cargo \\\n  test",
    "cargo `\n  test",
    "turbo run build",
    "next build",
];

const OTHERS: &[&str] = &[
    "",
    "   ",
    "cat tests/foo.rs",
    "grep cargo test",
    "grep -rn 'cargo test' .",
    "rg \"npm test\" docs",
    "echo cargo test",
    "echo \"now && cargo test\"",
    "git commit -m 'fix: cargo test; npm test'",
    "git diff --check",
    "git log -- tests/build.rs",
    "ls build",
    "cd tests",
    "mkdir -p build/check",
    "test -f Cargo.toml",
    "[ -d build ]",
    "cargo run",
    "cargo add serde",
    "cargo install cargo-nextest",
    "cargo fmt",
    "cargo test --help",
    "cargo --version",
    "tsc --version",
    "npm install",
    "npm ci",
    "npm i -D vitest eslint",
    "npm run dev",
    "npm start",
    "pnpm add -D jest",
    "npx create-something app",
    "pip install pytest mypy",
    "rustup component add clippy",
    "python tools/convert.py tests/menu.json",
    "python -c 'import pytest'",
    "node server.js",
    "node -e 'run(\"check.js\")'",
    "go run ./cmd/test",
    "go mod tidy",
    "make clean",
    "make install",
    "ruff format .",
    "prettier --write .",
    "vim scripts/check.ps1",
    "cat scripts/ci.sh | head -5",
    "Get-Content scripts/check.ps1",
    "Get-ChildItem tests -Recurse | Where-Object { $_.Name -match 'cargo test' }",
    "pkill -f vitest",
    "kill $(pgrep vitest)",
    "which cargo",
    "# cargo test",
    "ls # && cargo test",
    "cat > run.txt <<'EOF'\ncargo test\nEOF",
    "cat > run.txt <<-EOF\nnpm test\n\tEOF\nls",
    "@'\ncargo test\n'@ | Set-Content run.txt",
    "echo hi > cargo\necho test",
    "vite",
    "next dev",
    "$cargo.test",
    "C:\\tools\\oven.exe test",
    "'",
    "\"",
    "<<",
    "cat <<",
    "$(",
    "\\",
    "`",
    ">",
    "&",
];

#[test]
fn checks_are_recognised() {
    for command in CHECKS {
        assert!(is_check(command), "should be a check: {command}");
    }
}

#[test]
fn other_commands_are_not_checks() {
    for command in OTHERS {
        assert!(!is_check(command), "should not be a check: {command}");
    }
}

#[test]
fn odd_input_does_not_panic_or_hang() {
    let pieces = [
        "'", "\"", "\\", "`", "$(", "<<", "<<E", ">&", "@'\n", "é", "\r\n", "{", "#",
    ];
    for a in pieces {
        for b in pieces {
            for c in pieces {
                is_check(&format!("{a}{b}{c}cargo test{c}{a}"));
            }
        }
    }
    let nested = "bash -c '".repeat(200);
    is_check(&nested);
    is_check(&"cargo test; ".repeat(20_000));
}
