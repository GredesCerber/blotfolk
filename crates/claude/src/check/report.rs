//! What the output of a check says about its result, for checks whose exit code is
//! lost. Only clear words of well-known tools count; the text itself is not kept.

const FAILED: [&str; 17] = [
    "test result: FAILED",
    "error: test failed",
    "could not compile",
    "error[E",
    "error TS",
    "npm ERR!",
    "npm error",
    "ELIFECYCLE",
    "ERROR in ",
    "Failed to compile",
    "Command failed with exit code",
    "FAILED (",
    "BUILD FAILED",
    "Build FAILED",
    "FAILURES!",
    "Failed!  -",
    "--- FAIL",
];

const PASSED: [&str; 11] = [
    "test result: ok",
    "All checks passed",
    "Success: no issues found",
    "Found 0 errors",
    "Compiled successfully",
    "BUILD SUCCESSFUL",
    "Build succeeded",
    "Passed!  -",
    "built in ",
    // For tests cargo says `test` here, before it runs them.
    "Finished `dev`",
    "Finished `release`",
];

/// `3 failed`, `(2 errors, 1 warning)`.
const BAD_COUNTS: [&str; 3] = [" failed", " failing", " error"];
const GOOD_COUNTS: [&str; 2] = [" passed", " passing"];
/// `# fail 1` of Node's test runner, `Failed:   1`.
const BAD_TOTALS: [&str; 4] = ["# fail ", "ℹ fail ", "Failed: ", "Failures: "];
const GOOD_TOTALS: [&str; 2] = ["# pass ", "ℹ pass "];

/// A line of a test that passed: its name can speak of errors.
const GOOD_MARKS: [&str; 6] = ["✓", "✔", "√", "ok ", "PASS ", "- [x] "];

/// Passed, failed, or nothing certain.
pub fn verdict(text: &str) -> Option<bool> {
    let has = |words: &[&str]| words.iter().any(|w| text.contains(w));
    let is_good_test = |line: &str| GOOD_MARKS.iter().any(|m| line.trim_start().starts_with(m));
    let before = |words: &[&str]| {
        let lines = || text.lines().filter(|line| !is_good_test(line));
        words
            .iter()
            .any(|w| lines().any(|line| counted_before(line, w)))
    };
    let after = |words: &[&str]| words.iter().any(|w| counted_after(text, w));
    if has(&FAILED)
        || before(&BAD_COUNTS)
        || after(&BAD_TOTALS)
        || crossed(text)
        || text.lines().any(is_bad_line)
    {
        return Some(false);
    }
    let passed = has(&PASSED)
        || before(&GOOD_COUNTS)
        || after(&GOOD_TOTALS)
        || text.lines().any(is_good_line);
    passed.then_some(true)
}

/// A number other than zero stands right before one of the `word`s.
fn counted_before(text: &str, word: &str) -> bool {
    text.match_indices(word).any(|(at, _)| {
        let head = text.get(..at).unwrap_or_default().bytes().rev();
        head.take_while(u8::is_ascii_digit).any(|d| d != b'0')
    })
}

/// A number other than zero stands after one of the `word`s.
fn counted_after(text: &str, word: &str) -> bool {
    text.match_indices(word).any(|(at, _)| {
        let tail = text.get(at + word.len()..).unwrap_or_default();
        starts_with_count(tail)
    })
}

fn starts_with_count(text: &str) -> bool {
    let digits = text.trim_start_matches(' ').bytes();
    digits.take_while(u8::is_ascii_digit).any(|d| d != b'0')
}

/// `✗ 2`, `✖ 3 problems (1 error, 2 warnings)`; warnings alone are no failure.
fn crossed(text: &str) -> bool {
    text.match_indices(['✗', '✖']).any(|(at, mark)| {
        let tail = text.get(at + mark.len()..).unwrap_or_default();
        let line = tail.lines().next().unwrap_or_default();
        starts_with_count(line) && !line.contains("(0 errors")
    })
}

fn is_bad_line(line: &str) -> bool {
    let line = line.trim();
    line.starts_with("error: ")
        || line.starts_with("FAIL ")
        || line.starts_with("FAIL\t")
        || line == "FAIL"
        || exit_code(line).is_some_and(starts_with_count)
}

fn is_good_line(line: &str) -> bool {
    line == "OK" || line.starts_with("ok  \t")
}

/// The number in `exit 1`, `EXIT=1` or `exit code: 1`, if the line says nothing else.
/// Zero proves nothing: after a pipe it is the code of the last command.
fn exit_code(line: &str) -> Option<&str> {
    let start = line.get(..4).filter(|w| w.eq_ignore_ascii_case("exit"))?;
    let mut rest = line.get(start.len()..)?.trim_start_matches([' ', '_']);
    if let Some(word) = rest.get(..4).filter(|w| w.eq_ignore_ascii_case("code")) {
        rest = rest.get(word.len()..)?;
    }
    let number = rest.trim_start_matches([' ', ':', '=']);
    let is_number = !number.is_empty() && number.bytes().all(|b| b.is_ascii_digit());
    is_number.then_some(number)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clear_words_decide() {
        let failed = [
            "test result: FAILED. 3 passed; 1 failed; 0 ignored",
            "error: test failed, to rerun pass `--lib`",
            "error[E0308]: mismatched types",
            "error: could not compile `oven` (lib) due to 1 previous error",
            "src/a.ts(1,2): error TS2322: no",
            "Tests  1 failed | 8 passed (9)",
            "=== 2 failed, 10 passed in 3.1s ===",
            "  5 passing (1s)\n  1 failing",
            "# pass 7\n# fail 2",
            "✖ 3 problems (1 error, 2 warnings)",
            "✗ 2 checks",
            "npm ERR! code 1",
            "ERROR in ./src/a.js",
            "FAILED (failures=1)",
            "FAIL\toven/bread\t0.1s",
            " FAIL  src/oven.test.ts",
            "Found 3 errors in 1 file",
            "Failed!  - Failed:     1, Passed:     4",
            "some output\nexit 1",
            "EXIT=101",
            "exit code: 2",
        ];
        for text in failed {
            assert_eq!(verdict(text), Some(false), "{text}");
        }
        let passed = [
            "test result: ok. 12 passed; 0 failed; 0 ignored",
            "Tests  9 passed (9)",
            "=== 10 passed, 1 warning in 3.1s ===",
            "# pass 7\n# fail 0",
            "ℹ pass 7\nℹ fail 0",
            "✓ built in 1.2s",
            "    Finished `dev` profile [optimized] target(s) in 5s",
            "All checks passed!",
            "✖ 3 problems (0 errors, 3 warnings)\n4 passed",
            "ok  \toven/bread\t0.1s",
            "  ✓ shows 2 errors (5 ms)\n  √ keeps 3 failed loaves\nTests: 5 passed, 5 total",
            "ok 1 - finds 2 errors\n# pass 7\n# fail 0",
            "Ran 3 tests in 0.1s\n\nOK",
        ];
        for text in passed {
            assert_eq!(verdict(text), Some(true), "{text}");
        }
    }

    #[test]
    fn everything_else_says_nothing() {
        let unclear = [
            "",
            "exit 0",
            "exit 1 more thing",
            "0 passed; 0 failed",
            "    Finished `test` profile [unoptimized] target(s) in 5s",
            "Compiling oven v0.1.0",
            "2 warnings",
            "✖ 3 problems (0 errors, 3 warnings)",
            "the test failed last week",
            "é\u{1b}[31m failed",
        ];
        for text in unclear {
            assert_eq!(verdict(text), None, "{text}");
        }
    }
}
