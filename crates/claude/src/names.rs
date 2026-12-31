//! Short names for the screen: projects, tools, models.

use std::collections::BTreeSet;
use std::sync::Arc;

/// Every name is stored once: events repeat the same few tool names thousands of times.
#[derive(Default)]
pub struct Names(BTreeSet<Arc<str>>);

impl Names {
    pub fn get(&mut self, text: &str) -> Arc<str> {
        if let Some(known) = self.0.get(text) {
            return known.clone();
        }
        let new: Arc<str> = text.into();
        self.0.insert(new.clone());
        new
    }
}

/// At most `max` characters.
pub fn clip(text: &str, max: usize) -> &str {
    match text.char_indices().nth(max) {
        Some((end, _)) => text.get(..end).unwrap_or_default(),
        None => text,
    }
}

/// `mcp__server__do_it` is `do_it`.
pub fn short_tool(name: &str) -> &str {
    let short = match name.strip_prefix("mcp__") {
        Some(rest) => rest.rsplit("__").next().unwrap_or(rest),
        None => name,
    };
    clip(short, 40)
}

/// The family of a model: `claude-opus-5-6` and `opus[1m]` are both `opus`.
/// Empty when the text does not name a model.
pub fn short_model(text: &str) -> String {
    let lower = text.trim().to_ascii_lowercase();
    if lower.is_empty() || lower == "inherit" || lower.starts_with('<') {
        return String::new();
    }
    let (claude, name) = match lower.split_once("claude-") {
        Some((_, rest)) => (true, rest),
        None => (false, lower.as_str()),
    };
    let name = name.split(['[', '@']).next().unwrap_or(name);
    if !claude {
        return clip(name, 24).to_owned();
    }
    name.split('-')
        .find(|part| !part.is_empty() && part.chars().all(|c| c.is_ascii_alphabetic()))
        .unwrap_or(name)
        .to_owned()
}

/// The project a working folder belongs to: its last component, or the repository
/// when the folder is one of its worktrees. A drive is no name of a project: a worktree
/// right on it has its own name, and the root itself is called as it is written.
pub fn project(cwd: &str) -> &str {
    let is_drive = |p: &str| matches!(p.as_bytes(), [l, b':'] if l.is_ascii_alphabetic());
    let parts: Vec<&str> = cwd
        .split(['/', '\\'])
        .filter(|p| !p.is_empty() && !is_drive(p))
        .collect();
    let worktree = parts
        .iter()
        .position(|p| *p == "worktrees")
        .filter(|at| at + 1 < parts.len());
    let repository = worktree.and_then(|at| {
        parts
            .iter()
            .take(at)
            .rev()
            .find(|p| !matches!(**p, ".claude" | ".git"))
    });
    let own_name = worktree.and_then(|at| parts.get(at + 1));
    let name = repository.or(own_name).or(parts.last());
    name.copied().unwrap_or(cwd)
}

/// The folder of that project: the working folder itself, or the repository of a worktree.
pub fn project_folder(cwd: &str) -> &str {
    let name = project(cwd);
    // The name is a part of the text it came from.
    let end = (name.as_ptr() as usize + name.len()).checked_sub(cwd.as_ptr() as usize);
    end.and_then(|end| cwd.get(..end)).unwrap_or(cwd)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn projects() {
        let cases = [
            (r"C:\code\bakery", "bakery"),
            ("/home/someone/code/bakery/", "bakery"),
            (r"C:\code\bakery\.claude\worktrees\brave-owl", "bakery"),
            ("/code/bakery/.claude/worktrees/brave-owl/src", "bakery"),
            ("/code/bakery/worktrees/oven", "bakery"),
            ("/code/worktrees", "worktrees"),
            ("/worktrees/oven", "oven"),
            (r"C:\worktrees\oven", "oven"),
            (r"C:\.claude\worktrees\brave-owl", "brave-owl"),
            (r"C:\.claude\worktrees\brave-owl\src", "brave-owl"),
            (r"C:\bakery", "bakery"),
            (r"C:\", r"C:\"),
            ("/", "/"),
            ("", ""),
        ];
        for (cwd, name) in cases {
            assert_eq!(project(cwd), name, "{cwd}");
        }
    }

    #[test]
    fn folders_of_projects() {
        let cases = [
            (r"C:\code\bakery", r"C:\code\bakery"),
            ("/home/someone/code/bakery/", "/home/someone/code/bakery"),
            (
                r"C:\code\bakery\.claude\worktrees\brave-owl",
                r"C:\code\bakery",
            ),
            (r"C:\worktrees\oven", r"C:\worktrees\oven"),
            (
                r"C:\.claude\worktrees\brave-owl\src",
                r"C:\.claude\worktrees\brave-owl",
            ),
            // `C:` alone would be the current folder of that drive.
            (r"C:\", r"C:\"),
            ("/", "/"),
            ("", ""),
        ];
        for (cwd, folder) in cases {
            assert_eq!(project_folder(cwd), folder, "{cwd}");
        }
    }

    #[test]
    fn models() {
        let cases = [
            ("opus", "opus"),
            ("claude-opus-5-6", "opus"),
            ("claude-sonnet-5-6[1m]", "sonnet"),
            ("claude-3-5-haiku-20241022", "haiku"),
            ("us.anthropic.claude-fable-5-2", "fable"),
            ("inherit", ""),
            ("<synthetic>", ""),
            ("", ""),
        ];
        for (full, short) in cases {
            assert_eq!(short_model(full), short, "{full}");
        }
    }

    #[test]
    fn tools() {
        assert_eq!(short_tool("Bash"), "Bash");
        assert_eq!(short_tool("mcp__some_server__open_page"), "open_page");
        assert_eq!(short_tool("mcp__odd"), "odd");
    }

    #[test]
    fn clipping_keeps_whole_characters() {
        assert_eq!(clip("привет", 3), "при");
        assert_eq!(clip("ab", 3), "ab");
    }
}
