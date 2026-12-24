//! Reads Claude Code transcripts from disk and turns them into events.
//!
//! Read only. Prompt, reply, command and file texts are reduced to yes/no answers
//! while a line is being parsed and never leave this crate.

mod activity;
mod chat;
mod check;
mod feed;
mod journal;
mod lenient;
mod line;
mod meta;
mod names;
mod process;
mod reader;
mod replay;
mod run;
mod said;
mod sessions;
mod track;
mod tree;

use std::path::{Path, PathBuf};

pub use process::Probe;
pub use reader::Reader;
pub use said::Who;

/// `$CLAUDE_CONFIG_DIR` or `~/.claude`.
/// The folder everybody has, and not another one set for a second account.
pub fn is_usual(home: &Path) -> bool {
    std::env::home_dir().is_some_and(|usual| usual.join(".claude") == home)
}

pub fn default_home() -> Option<PathBuf> {
    match std::env::var_os("CLAUDE_CONFIG_DIR") {
        Some(dir) if !dir.is_empty() => Some(PathBuf::from(dir)),
        _ => std::env::home_dir().map(|home| home.join(".claude")),
    }
}
