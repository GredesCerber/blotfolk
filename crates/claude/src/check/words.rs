//! Does one simple command run a test, a lint or a build?

use super::{Check, MAX_DEPTH, Shell, looks};

// Word lists are plain strings: easier to read and to extend than one word a line.

/// These are always checks.
const TOOLS: &str = "actionlint ava basedpyright clang-tidy compileall ctest detekt eslint flake8 \
    golangci-lint hadolint jest karma ktlint markdownlint mocha mypy nox oxlint phpstan phpunit \
    py.test py_compile pylint pyright pytest rspec rubocop shellcheck staticcheck stylelint \
    svelte-check swiftlint tox tsc unittest vitest vue-tsc yamllint";

/// These are checks with one of the subcommands.
const SUBCOMMANDS: &[(&str, &str)] = &[
    (
        "cargo",
        "test t clippy check c build b nextest bench deny audit llvm-cov miri hack",
    ),
    ("docker podman docker-compose", "build"),
    ("go", "test vet build"),
    ("dotnet xcodebuild swift zig bazel bazelisk", "test build"),
    ("ruff", "check"),
    ("biome", "check lint ci"),
    ("deno", "test lint check"),
    ("playwright tap", "test"),
    ("cypress pre-commit", "run"),
    ("flutter dart", "test build analyze"),
    ("mix sbt lein", "test compile"),
    ("mvn mvnw", "test verify package compile install"),
    ("rails rake composer", "test spec lint"),
    ("terraform tofu", "validate"),
    ("helm", "lint"),
];

/// Formatters are checks only when they do not write: name, subcommand, flags.
const FORMATTERS: &[(&str, &str, &str)] = &[
    ("cargo", "fmt", "--check"),
    ("ruff", "format", "--check"),
    ("dotnet", "format", "--verify-no-changes"),
    ("black rustfmt", "", "--check"),
    ("isort", "", "--check --check-only -c"),
    ("prettier", "", "--check -c -l --list-different"),
];

/// Asks a tool about itself or sets it up; nothing is checked.
const NO_WORK: &str = "--version --help -V --init --showConfig --print-config";

/// Tools that run a project's own scripts or targets.
const RUNNERS: &str = "make gmake nmake ninja just task turbo nx lerna next vite astro nuxt ng \
    gatsby expo webpack rollup npm-run-all run-s run-p";

/// Runners that build when no target is given.
const DEFAULT_BUILD: &str = "make gmake nmake ninja webpack";

/// Commands that only start another command.
const PREFIXES: &str = "sudo time nohup nice command exec env if then else elif do while until ! \
    try stdbuf xvfb-run npx bunx pnpx uvx cross-env call . source";

/// `uv run pytest`: the command comes after `run`.
const LAUNCHERS: &str = "uv poetry pipenv pdm hatch rye bundle mise dotenvx doppler";

/// Flags followed by a value that must not be taken for a command word.
const VALUE_FLAGS: &str = "--manifest-path --target-dir --config --color --prefix --filter --dir \
    --cwd --package --with --directory --project --cd -c -f -j -p -d -u \
    -executionpolicy -workingdirectory -windowstyle";

/// Parts of script and target names: `test:unit`, `type-check`, `app:lint`.
const NAME_PARTS: &str = "test tests lint build typecheck types tsc check ci e2e verify validate \
    unit eslint clippy";

/// Names with these parts do something else: `check-updates`, `deploy:check`.
const OTHER_PARTS: &str = "updates update upgrade outdated deploy publish";

const GRADLE_TASKS: &str = "test check build assemble lint compile connected detekt ktlint";

const SCRIPT_TYPES: &str = "ps1 sh bash bat cmd py js mjs cjs ts";

pub fn listed(list: &str, word: &str) -> bool {
    list.split_ascii_whitespace().any(|w| w == word)
}

/// Yes, and the exit code of the command says how it went.
fn yes(is_check: bool) -> Check {
    if is_check { Check::Telling } else { Check::No }
}

pub fn runs_check(words: &[&str], depth: u8) -> Check {
    if words.iter().any(|w| listed(NO_WORK, w)) {
        return Check::No;
    }
    let Some((first, mut rest)) = words.split_first() else {
        return Check::No;
    };
    if depth >= MAX_DEPTH {
        return Check::No;
    }
    let deeper = |rest: &[&str]| runs_check(rest, depth + 1);
    if is_assignment(first) {
        // `A=1 cargo test` and PowerShell's `$out = cargo test`.
        if rest.first() == Some(&"=") {
            rest = rest.get(1..).unwrap_or_default();
        }
        return runs_check(rest, depth);
    }
    let name = program(first);
    let name = name.as_str();
    let sub = positional(rest, "").first().copied().unwrap_or_default();
    let flags = || rest.iter().take_while(|w| **w != "--");
    let has_flag = |wanted: &str| flags().any(|w| listed(wanted, w));
    if listed(TOOLS, name) || is_formatter_check(name, sub, rest) {
        return Check::Telling;
    }
    match (name, sub) {
        ("cargo", "xtask") | ("docker" | "podman", "compose" | "buildx") => {
            let words = positional(rest, "");
            return yes(words.get(1).is_some_and(|task| is_check_name(task)));
        }
        // `command -v tsc` only looks for a program.
        ("command", _) if has_flag("-v") => return Check::No,
        _ => {}
    }
    if let Some((_, subs)) = SUBCOMMANDS.iter().find(|(names, _)| listed(names, name)) {
        return yes(listed(subs, sub));
    }
    if listed(PREFIXES, name) {
        return deeper(positional_tail(rest, ""));
    }
    if listed(RUNNERS, name) {
        let targets = positional(rest, "");
        let whole = targets.iter().all(|t| *t == "all") && listed(DEFAULT_BUILD, name);
        return yes(whole || targets.iter().any(|t| is_check_name(t)));
    }
    if listed(LAUNCHERS, name) {
        return match positional_tail(rest, "").split_first() {
            Some((&("run" | "exec" | "x"), tail)) => deeper(positional_tail(tail, "")),
            _ => Check::No,
        };
    }
    match name {
        "xargs" => deeper(positional_tail(rest, "-n -P -I -L -s -a -E")),
        "timeout" | "gtimeout" => deeper(positional_tail(rest, "").get(1..).unwrap_or_default()),
        "npm" | "pnpm" | "yarn" | "bun" => package_script(name, rest, depth),
        "gradle" | "gradlew" => yes(positional(rest, "").iter().any(|t| is_gradle_check(t))),
        "cmake" => yes(has_flag("--build")),
        "python" | "python3" | "py" | "pypy" => python(rest, depth),
        "node" if has_flag("-e --eval -p --print") => Check::No,
        "node" if has_flag("--test --check") => Check::Telling,
        "node" => match positional_tail(rest, "").first() {
            Some(script) if is_check_file(script, false) => Check::Telling,
            Some(script) => deeper(&[*script]),
            None => Check::No,
        },
        "bash" | "sh" | "zsh" | "dash" => shell(rest, depth),
        "pwsh" | "powershell" => powershell(rest, depth),
        "cmd" => match rest.split_first() {
            Some((flag, tail)) if flag.eq_ignore_ascii_case("/c") => {
                nested(tail, Shell::Bash, depth)
            }
            _ => Check::No,
        },
        "wsl" => nested(positional_tail(rest, ""), Shell::Bash, depth),
        _ => yes(is_check_file(first, true)),
    }
}

/// The flag may stand after `--`: `cargo fmt --all -- --check`.
fn is_formatter_check(name: &str, sub: &str, rest: &[&str]) -> bool {
    FORMATTERS.iter().any(|(names, wanted, flags)| {
        listed(names, name)
            && (wanted.is_empty() || *wanted == sub)
            && rest.iter().any(|w| listed(flags, w))
    })
}

/// The words of a command, or one word that holds a whole command line.
fn nested(words: &[&str], shell: Shell, depth: u8) -> Check {
    match words {
        [one] => looks(one, shell, depth + 1),
        many => runs_check(many, depth + 1),
    }
}

/// `npm run test:unit`, `pnpm --filter app build`, `yarn vitest`, `npm t`.
fn package_script(manager: &str, rest: &[&str], depth: u8) -> Check {
    if depth >= MAX_DEPTH {
        return Check::No;
    }
    // For pnpm `-w` is a flag without a value.
    let values = if manager == "npm" {
        "-w --workspace"
    } else {
        ""
    };
    let words = positional_tail(rest, values);
    let Some((sub, tail)) = words.split_first() else {
        return Check::No;
    };
    let after = |n: usize| tail.get(n..).unwrap_or_default();
    match *sub {
        "run" | "run-script" => {
            let script = positional(tail, values);
            yes(script.first().is_some_and(|s| is_check_name(s)))
        }
        "exec" | "dlx" | "x" => runs_check(positional_tail(tail, values), depth + 1),
        // `yarn workspace web test`, `yarn workspaces foreach run test`.
        "workspace" => package_script(manager, after(1), depth + 1),
        "workspaces" | "foreach" => package_script(manager, tail, depth + 1),
        "t" | "tst" => yes(manager == "npm"),
        // `npm ci` installs, `yarn check` looks at the lock file.
        "ci" | "check" => Check::No,
        other if is_check_name(other) => Check::Telling,
        _ => runs_check(words, depth + 1),
    }
}

fn python(rest: &[&str], depth: u8) -> Check {
    let module = rest.iter().position(|w| *w == "-m");
    if let Some(at) = module {
        let tail = rest.get(at + 1..).unwrap_or_default();
        if tail.first() == Some(&"build") {
            return Check::Telling;
        }
        return runs_check(tail, depth + 1);
    }
    let words = positional(rest, "");
    yes(match words.split_first() {
        Some((script, tail)) if program(script) == "manage" => {
            matches!(tail.first(), Some(&"test" | &"check"))
        }
        Some((script, _)) => is_check_file(script, false),
        None => false,
    })
}

fn shell(rest: &[&str], depth: u8) -> Check {
    for (i, word) in rest.iter().enumerate() {
        let Some(flags) = word.strip_prefix('-') else {
            return yes(is_check_file(word, true));
        };
        if !flags.starts_with('-') && flags.ends_with('c') {
            let command = rest.get(i + 1).copied().unwrap_or_default();
            return looks(command, Shell::Bash, depth + 1);
        }
    }
    Check::No
}

fn powershell(rest: &[&str], depth: u8) -> Check {
    for (i, word) in rest.iter().enumerate() {
        let tail = rest.get(i + 1..).unwrap_or_default();
        match word.to_ascii_lowercase().as_str() {
            "-file" | "-f" => return yes(tail.first().is_some_and(|s| is_check_file(s, true))),
            "-command" | "-c" => return nested(tail, Shell::PowerShell, depth),
            _ => {}
        }
    }
    nested(positional_tail(rest, ""), Shell::PowerShell, depth)
}

/// `tools/x/Eslint.cmd` is `eslint`.
fn program(word: &str) -> String {
    let base = word.rsplit(['/', '\\']).next().unwrap_or(word);
    let lower = base.to_ascii_lowercase();
    let short = [".exe", ".cmd", ".bat", ".js", ".mjs", ".cjs", ".py"]
        .iter()
        .find_map(|ext| lower.strip_suffix(ext));
    short.unwrap_or(&lower).to_owned()
}

/// `NAME=value`, `$name=value`, `$env:NAME`.
pub fn is_assignment(word: &str) -> bool {
    let name = word.split('=').next().unwrap_or(word);
    let plain = |c: char| c.is_ascii_alphanumeric() || c == '_' || c == ':';
    match name.strip_prefix('$') {
        Some(name) => name.chars().all(plain),
        None => word.contains('=') && !name.is_empty() && name.chars().all(plain),
    }
}

/// Everything from the first word that is not a flag. `more`: flags that take a value
/// besides the usual ones.
fn positional_tail<'a, 'b>(words: &'a [&'b str], more: &str) -> &'a [&'b str] {
    let mut at = 0;
    while let Some(word) = words.get(at) {
        if !word.starts_with(['-', '+']) {
            break;
        }
        let with_value = listed(VALUE_FLAGS, &word.to_ascii_lowercase()) || listed(more, word);
        at += if with_value { 2 } else { 1 };
    }
    words.get(at..).unwrap_or_default()
}

/// All words that are not flags, their values or `NAME=value`.
fn positional<'b>(words: &[&'b str], more: &str) -> Vec<&'b str> {
    let mut out = Vec::new();
    let mut rest = words;
    loop {
        rest = positional_tail(rest, more);
        let Some((word, tail)) = rest.split_first() else {
            return out;
        };
        if !word.contains('=') {
            out.push(*word);
        }
        rest = tail;
    }
}

/// The name of a script or target.
fn is_check_name(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    let parts = || lower.split([':', '-', '_', '.', '/']);
    parts().any(|p| listed(NAME_PARTS, p)) && !parts().any(|p| listed(OTHER_PARTS, p))
}

fn is_gradle_check(task: &str) -> bool {
    let task = task.rsplit(':').next().unwrap_or(task);
    let mut words = GRADLE_TASKS.split_ascii_whitespace();
    words.any(|w| task.starts_with(w)) || task.contains("Test")
}

/// A script of the project: `scripts/check.ps1`, `ci.sh`, `run-tests.sh`.
fn is_check_file(path: &str, is_shell: bool) -> bool {
    let base = path.rsplit(['/', '\\']).next().unwrap_or(path);
    let lower = base.to_ascii_lowercase();
    let Some((stem, ext)) = lower.rsplit_once('.') else {
        return false;
    };
    if !listed(SCRIPT_TYPES, ext) {
        return false;
    }
    let parts: Vec<&str> = stem.split(['-', '_', '.']).collect();
    let is = |part: Option<&&str>, names: &str| part.is_some_and(|p| listed(names, p));
    // `unit-tests.sh` is a check, `deploy-check.sh` is a deployment.
    is(parts.first(), "check checks ci test tests lint")
        || is(parts.last(), "test tests lint")
        || matches!(parts[..], ["type" | "types", "check"])
        || (is_shell && is(parts.first(), "build verify typecheck"))
}
