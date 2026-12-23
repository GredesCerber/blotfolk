//! Does a shell command look like a test, a lint or a build? Judged by command
//! words, so `cat tests/foo.rs` and `grep cargo test` are not checks.

mod split;

use split::{Command, commands};

/// Longer commands carry data, not more commands.
const MAX_LEN: usize = 32 * 1024;
/// `bash -c "pwsh -Command '...'"` and the like.
const MAX_DEPTH: u8 = 4;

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

/// Formatters are checks only when they do not write.
const FORMATTERS: &[(&str, &str)] = &[
    ("prettier", "--check -c -l --list-different"),
    ("black ruff cargo rustfmt", "--check"),
    ("isort", "--check --check-only -c"),
    ("dotnet", "--verify-no-changes"),
];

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

const GRADLE_TASKS: &str = "test check build assemble lint compile connected detekt ktlint";

const SCRIPT_TYPES: &str = "ps1 sh bash bat cmd py js mjs cjs ts";

fn listed(list: &str, word: &str) -> bool {
    list.split_ascii_whitespace().any(|w| w == word)
}

pub fn is_check(command: &str) -> bool {
    looks(command, 0)
}

fn looks(command: &str, depth: u8) -> bool {
    let text = crate::names::clip(command, MAX_LEN);
    depth < MAX_DEPTH && commands(text).iter().any(|c| judge(c, depth))
}

fn judge(command: &Command, depth: u8) -> bool {
    let words: Vec<&str> = command.iter().map(String::as_str).collect();
    let asks_only = |w: &&str| matches!(*w, "--version" | "--help" | "-V");
    !words.iter().any(asks_only) && runs_check(&words, depth)
}

fn runs_check(words: &[&str], depth: u8) -> bool {
    let Some((first, mut rest)) = words.split_first() else {
        return false;
    };
    if depth >= MAX_DEPTH {
        return false;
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
    let flags = || rest.iter().take_while(|w| **w != "--");
    let has_flag = |wanted: &str| flags().any(|w| listed(wanted, w));
    if listed(TOOLS, name) {
        return true;
    }
    if FORMATTERS
        .iter()
        .any(|(names, f)| listed(names, name) && has_flag(f))
    {
        return true;
    }
    if let Some((_, subs)) = SUBCOMMANDS.iter().find(|(names, _)| listed(names, name)) {
        return positional(rest).first().is_some_and(|s| listed(subs, s));
    }
    if listed(PREFIXES, name) {
        return deeper(positional_tail(rest));
    }
    if listed(RUNNERS, name) {
        let targets = positional(rest);
        return targets.iter().any(|t| is_check_name(t))
            || (targets.is_empty() && listed(DEFAULT_BUILD, name));
    }
    if listed(LAUNCHERS, name) {
        return match positional_tail(rest).split_first() {
            Some((&("run" | "exec" | "x"), tail)) => deeper(positional_tail(tail)),
            _ => false,
        };
    }
    match name {
        "timeout" | "gtimeout" => deeper(positional_tail(rest).get(1..).unwrap_or_default()),
        "npm" | "pnpm" | "yarn" | "bun" => package_script(name, rest, depth),
        "gradle" | "gradlew" => positional(rest).iter().any(|t| is_gradle_check(t)),
        "cmake" => has_flag("--build"),
        "python" | "python3" | "py" | "pypy" => python(rest, depth),
        "node" if has_flag("-e --eval -p --print") => false,
        "node" => {
            let script = positional_tail(rest).first();
            has_flag("--test --check")
                || script.is_some_and(|s| deeper(&[*s]) || is_check_file(s, false))
        }
        "bash" | "sh" | "zsh" | "dash" => shell(rest, depth),
        "pwsh" | "powershell" => powershell(rest, depth),
        "cmd" => match rest.split_first() {
            Some((flag, tail)) => flag.eq_ignore_ascii_case("/c") && nested(tail, depth),
            None => false,
        },
        "wsl" => nested(positional_tail(rest), depth),
        _ => is_check_file(first, true),
    }
}

/// The words of a command, or one word that holds a whole command line.
fn nested(words: &[&str], depth: u8) -> bool {
    match words {
        [one] => looks(one, depth + 1),
        many => runs_check(many, depth + 1),
    }
}

/// `npm run test:unit`, `pnpm --filter app build`, `yarn vitest`, `npm t`.
fn package_script(manager: &str, rest: &[&str], depth: u8) -> bool {
    let mut words = positional_tail(rest);
    if manager == "npm" && matches!(rest.first(), Some(&"-w" | &"--workspace")) {
        words = positional_tail(rest.get(2..).unwrap_or_default());
    }
    let Some((sub, tail)) = words.split_first() else {
        return false;
    };
    match *sub {
        "run" | "run-script" => positional(tail).first().is_some_and(|s| is_check_name(s)),
        "exec" | "dlx" | "x" => runs_check(positional_tail(tail), depth + 1),
        "t" | "tst" => manager == "npm",
        // `npm ci` installs, `yarn check` looks at the lock file.
        "ci" | "check" => false,
        other => is_check_name(other) || runs_check(words, depth + 1),
    }
}

fn python(rest: &[&str], depth: u8) -> bool {
    let module = rest.iter().position(|w| *w == "-m");
    if let Some(at) = module {
        let tail = rest.get(at + 1..).unwrap_or_default();
        return tail.first() == Some(&"build") || runs_check(tail, depth + 1);
    }
    let words = positional(rest);
    match words.split_first() {
        Some((script, tail)) if program(script) == "manage" => {
            matches!(tail.first(), Some(&"test" | &"check"))
        }
        Some((script, _)) => is_check_file(script, false),
        None => false,
    }
}

fn shell(rest: &[&str], depth: u8) -> bool {
    for (i, word) in rest.iter().enumerate() {
        let Some(flags) = word.strip_prefix('-') else {
            return is_check_file(word, true);
        };
        if !flags.starts_with('-') && flags.ends_with('c') {
            return rest.get(i + 1).is_some_and(|c| looks(c, depth + 1));
        }
    }
    false
}

fn powershell(rest: &[&str], depth: u8) -> bool {
    for (i, word) in rest.iter().enumerate() {
        let tail = rest.get(i + 1..).unwrap_or_default();
        match word.to_ascii_lowercase().as_str() {
            "-file" | "-f" => return tail.first().is_some_and(|s| is_check_file(s, true)),
            "-command" | "-c" => return nested(tail, depth),
            _ => {}
        }
    }
    nested(positional_tail(rest), depth)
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
fn is_assignment(word: &str) -> bool {
    let name = word.split('=').next().unwrap_or(word);
    let plain = |c: char| c.is_ascii_alphanumeric() || c == '_' || c == ':';
    match name.strip_prefix('$') {
        Some(name) => name.chars().all(plain),
        None => word.contains('=') && !name.is_empty() && name.chars().all(plain),
    }
}

/// Everything from the first word that is not a flag.
fn positional_tail<'a, 'b>(words: &'a [&'b str]) -> &'a [&'b str] {
    let mut at = 0;
    while let Some(word) = words.get(at) {
        if !word.starts_with(['-', '+']) {
            break;
        }
        at += if listed(VALUE_FLAGS, &word.to_ascii_lowercase()) {
            2
        } else {
            1
        };
    }
    words.get(at..).unwrap_or_default()
}

/// All words that are not flags, their values or `NAME=value`.
fn positional<'b>(words: &[&'b str]) -> Vec<&'b str> {
    let mut out = Vec::new();
    let mut rest = words;
    loop {
        rest = positional_tail(rest);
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
    lower
        .split([':', '-', '_', '.', '/'])
        .any(|part| listed(NAME_PARTS, part))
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
    let names = "check checks ci test tests lint";
    is(parts.first(), names)
        || is(parts.last(), names)
        || (is_shell && is(parts.first(), "build verify typecheck"))
}

#[cfg(test)]
mod tests;
