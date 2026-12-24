use super::{Check, Shell, judge};

fn is_check(command: &str) -> bool {
    judge(command, Shell::Bash) != Check::No
}

const CHECKS: &[&str] = &[
    "cargo test",
    "cargo t -p oven",
    "cargo +nightly clippy --all-targets -- -D warnings",
    "cargo --color never test",
    "cargo --manifest-path run/Cargo.toml build",
    "cargo nextest run",
    "cargo fmt --all -- --check",
    "cargo fmt --check",
    "cargo xtask ci",
    "docker build -t oven .",
    "docker compose build web",
    "yarn workspace web test",
    "yarn workspaces foreach run test",
    "npm run -w web test",
    "npm run --workspace web test:unit",
    "make all",
    "type-check/lint.sh",
    "bash scripts/type-check.sh",
    "git ls-files '*.py' | xargs -n 1 python -m py_compile",
    "bash scripts/unit-tests.sh",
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
    "cargo run -- --check",
    "cargo xtask release",
    "command -v tsc",
    "npx tsc --init",
    "npm run check-updates",
    "bash deploy-check.sh",
    "./deploy-check.sh",
    "docker run oven test",
    "docker compose up",
    "yarn workspace web add vitest",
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

#[test]
fn the_exit_code_may_belong_to_something_else() {
    use Check::{Hidden, Partly, Telling};
    let cases = [
        ("cargo test", Telling),
        ("cd oven && cargo test && echo fine", Telling),
        ("cargo test;", Telling),
        ("(cd web && npm test)", Telling),
        ("ls | head; cargo test", Telling),
        ("cargo test || exit 1", Telling),
        ("cargo test || exit 1; echo done", Telling),
        ("cargo clippy && cargo test", Telling),
        ("for i in 1 2; do cargo test; done", Telling),
        ("set -o pipefail; cargo test | tail -5", Telling),
        ("set -euo pipefail\ncargo test | tee log\necho ok", Telling),
        (
            "cargo test > log 2>&1; code=$?; tail log; exit $code",
            Telling,
        ),
        ("cargo test | tail -5; exit ${PIPESTATUS[0]}", Telling),
        ("cargo test 2>&1 | tail -20", Hidden),
        ("(cargo test) | tail -20", Hidden),
        ("cd oven && cargo test | tail -20", Hidden),
        ("cargo test |\n tail -20", Hidden),
        ("npm test; echo $?", Hidden),
        ("npm test\necho done", Hidden),
        ("npm test || true", Hidden),
        ("npm test && echo ok || echo bad", Hidden),
        ("npm test &", Hidden),
        ("cargo test | tail -5; exit $?", Hidden),
        ("set -e; cargo test | tail -5", Hidden),
        ("if cargo test; then echo ok; fi", Hidden),
        ("out=$(cargo test 2>&1); echo $out", Hidden),
        ("bash -c 'cargo test | tail'", Hidden),
        ("cargo fmt --check; cargo test", Partly),
        ("cargo clippy | tail -3; cargo test", Partly),
        ("cargo clippy | tail -3; cargo test | tail -3", Hidden),
    ];
    for (command, expected) in cases {
        assert_eq!(judge(command, Shell::Bash), expected, "{command}");
    }
}

#[test]
fn powershell_keeps_the_code_of_the_last_program() {
    use Check::{Hidden, Partly, Telling};
    let cases = [
        ("cargo test 2>&1 | Select-Object -Last 5", Telling),
        ("cargo test *> log.txt; \"exit $LASTEXITCODE\"", Telling),
        ("$out = cargo test; $out | Select-Object -Last 5", Telling),
        (
            "npm test; if ($LASTEXITCODE -ne 0) { Write-Host bad }",
            Telling,
        ),
        ("npm test; Get-Content log.txt", Telling),
        ("npm test | findstr oven", Hidden),
        ("npm test; git status", Hidden),
        ("npm test && git push", Telling),
        ("npm run lint; npm test", Partly),
    ];
    for (command, expected) in cases {
        assert_eq!(judge(command, Shell::PowerShell), expected, "{command}");
    }
}
