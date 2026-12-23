//! Does a shell command run a test, a lint or a build, and does its exit code say how
//! that went? Judged by command words, so `cat tests/foo.rs` and `grep cargo test` are
//! not checks.

mod report;
mod split;
mod words;

pub use report::verdict;

use split::{Command, Next, commands};
use words::{is_assignment, listed, runs_check};

/// Longer commands carry data, not more commands.
const MAX_LEN: usize = 32 * 1024;
/// `bash -c "pwsh -Command '...'"` and the like.
const MAX_DEPTH: u8 = 4;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shell {
    Bash,
    PowerShell,
}

/// What a command line has to do with checks.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Check {
    #[default]
    No,
    /// The exit code says how the check went.
    Telling,
    /// The exit code belongs to something after it: `cargo test | tail`.
    Hidden,
    /// Several checks, some of them hidden: only a failure is certain.
    Partly,
}

impl Check {
    fn and(self, other: Check) -> Check {
        match (self, other) {
            (Check::No, one) | (one, Check::No) => one,
            (a, b) if a == b => a,
            _ => Check::Partly,
        }
    }
}

pub fn judge(command: &str, shell: Shell) -> Check {
    looks(command, shell, 0)
}

fn looks(text: &str, shell: Shell, depth: u8) -> Check {
    if depth >= MAX_DEPTH {
        return Check::No;
    }
    let line = commands(crate::names::clip(text, MAX_LEN));
    let mut all = Check::No;
    let mut strict = Strict::default();
    for (i, command) in line.iter().enumerate() {
        let words: Vec<&str> = command.words.iter().map(String::as_str).collect();
        strict.learn(&words);
        let mut found = runs_check(&words, depth);
        if found != Check::No && is_hidden(line.get(i..).unwrap_or_default(), shell, strict) {
            found = Check::Hidden;
        }
        all = all.and(found);
    }
    all
}

/// Bash options that keep a failure from being lost.
#[derive(Clone, Copy, Default)]
struct Strict {
    /// `set -e`
    stops: bool,
    /// `set -o pipefail`
    pipes: bool,
}

impl Strict {
    fn learn(&mut self, words: &[&str]) {
        if let Some((&"set", options)) = words.split_first() {
            let short = |w: &&str| w.starts_with('-') && !w.starts_with("--");
            self.stops |= options.iter().filter(|w| short(w)).any(|w| w.contains('e'));
            self.stops |= options.contains(&"errexit");
            self.pipes |= options.contains(&"pipefail");
        }
    }
}

/// Whether the exit code of the line can be fine although its first command failed.
fn is_hidden(line: &[Command], shell: Shell, strict: Strict) -> bool {
    let Some(first) = line.first() else {
        return false;
    };
    if first.next == Next::Background {
        return true;
    }
    // `cargo test > log; code=$?; tail log; exit $code`
    let kept = match line.last().map(|c| c.words.as_slice()) {
        Some([exit, code]) if exit == "exit" && code.starts_with('$') => Some(code),
        _ => None,
    };
    let bash = shell == Shell::Bash;
    // Whether a failure of the first command leads on to the next one.
    let mut reached = false;
    let mut next = first.next;
    for (i, command) in line.iter().enumerate().skip(1) {
        match next {
            Next::Pipe if i == 1 => {
                reached =
                    !bash || !(strict.pipes || kept.is_some_and(|c| c.contains("PIPESTATUS")));
            }
            Next::Pipe | Next::And => {}
            // `cargo test || exit 1` passes the failure on.
            Next::Or if exits_badly(command) => return false,
            Next::Or => reached = true,
            _ => reached |= !bash || !(strict.stops || kept.is_some()),
        }
        if reached && sets_code(command, shell) {
            return true;
        }
        next = command.next;
    }
    false
}

fn exits_badly(command: &Command) -> bool {
    matches!(command.words.as_slice(), [exit, code] if exit == "exit" && code != "0")
}

/// PowerShell keeps the exit code of the last program; its own commands, strings and
/// expressions leave it alone. In Bash everything counts except the end of a block.
fn sets_code(command: &Command, shell: Shell) -> bool {
    const OWN: &str = "echo write sort select where foreach measure tee if else elseif try catch \
        finally switch return exit throw sls gc cat ls dir cd pwd sleep rm cp mv ft fl for while do";
    const VERBS: &str = "get set out select write format sort where foreach measure tee test start \
        stop new remove copy move join split convertto convertfrom add clear compare export \
        import push pop resolve";
    let mut words = command.words.iter().map(String::as_str);
    let Some(mut word) = words.next() else {
        return false;
    };
    if shell == Shell::Bash {
        return !matches!(word, "fi" | "done" | "esac");
    }
    if is_assignment(word) {
        match (words.next(), words.next()) {
            (Some("="), Some(value)) => word = value,
            _ => return false,
        }
    }
    let lower = word.to_ascii_lowercase();
    let is_text = lower.contains(' ') && !lower.ends_with(".exe");
    let is_own = match lower.split_once('-') {
        Some((verb, _)) => listed(VERBS, verb),
        None => listed(OWN, &lower),
    };
    let starts_well = lower.starts_with(|c: char| c.is_ascii_alphabetic() || "./~\\".contains(c));
    starts_well && !is_text && !is_own
}

#[cfg(test)]
mod tests;
