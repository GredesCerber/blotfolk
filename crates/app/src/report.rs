//! The last message of an agent or a chat, made ready for the reading sheet: plain lines
//! and the links and files it names. It lives only while the sheet is open.

use std::path::{Path, PathBuf};

use guild_gfx::font;

/// Something in the text that can be opened.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Link {
    /// Always `https://`.
    Web { label: String, url: String },
    /// An existing file or folder; it is shown in Explorer, never run.
    File { label: String, path: PathBuf },
}

impl Link {
    pub fn label(&self) -> &str {
        match self {
            Link::Web { label, .. } | Link::File { label, .. } => label,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    Plain,
    Heading,
    Code,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Report {
    pub text: String,
    pub links: Vec<Link>,
}

const MOST_LINKS: usize = 10;
/// Addresses looked at in one text: a pull request is often the last of many.
const MOST_URLS: usize = 200;
const LONGEST_URL: usize = 2_048;
const MOST_OF_HOST: usize = 30;
/// Words looked up on the disk at most.
const MOST_LOOKS: usize = 300;

impl Report {
    /// Looks for links and for files that exist, relative ones in `folder`.
    pub fn new(text: &str, folder: &str) -> Self {
        let mut links = Vec::new();
        for url in urls(text) {
            let link = Link::Web {
                label: name_of(&url),
                url,
            };
            if !links.contains(&link) {
                links.push(link);
            }
        }
        // Pull requests first: they are what one opens most.
        links.sort_by_key(|l| !l.label().starts_with("PR "));
        for path in paths(text, folder) {
            let known = |l: &Link| matches!(l, Link::File { path: p, .. } if *p == path);
            if !links.iter().any(known) {
                let label = path.file_name().unwrap_or(path.as_os_str());
                links.push(Link::File {
                    label: label.to_string_lossy().into_owned(),
                    path,
                });
            }
        }
        links.truncate(MOST_LINKS);
        Self {
            text: text.to_string(),
            links,
        }
    }

    /// The text as lines not wider than `width`, without the signs of Markdown.
    pub fn lines(&self, width: i32) -> Vec<(Tone, String)> {
        let mut out = Vec::new();
        let mut code = false;
        for raw in self.text.lines() {
            let line = raw.trim_end();
            if line.trim_start().starts_with("```") {
                code = !code;
                continue;
            }
            if code {
                wrap(line, width, Tone::Code, "", &mut out);
                continue;
            }
            let start = line.trim_start();
            let title = start.trim_start_matches('#');
            if title.len() < start.len() && title.starts_with(' ') {
                if out.last().is_some_and(|(_, line)| !line.is_empty()) {
                    out.push((Tone::Plain, String::new()));
                }
                wrap(&clean(title.trim()), width, Tone::Heading, "", &mut out);
                continue;
            }
            let indent = "  ".repeat(((line.len() - start.len()) / 2).min(4));
            let bullet = ["- ", "* ", "+ "]
                .iter()
                .find_map(|b| start.strip_prefix(b));
            match bullet {
                Some(rest) => {
                    let text = format!("{indent}• {}", clean(rest));
                    wrap(&text, width, Tone::Plain, &format!("{indent}  "), &mut out);
                }
                None => wrap(&clean(line), width, Tone::Plain, &indent, &mut out),
            }
        }
        out
    }
}

/// Without the stars of bold text, back quotes and the address part of links.
fn clean(line: &str) -> String {
    let line = line.replace("**", "").replace('`', "");
    let mut out = String::with_capacity(line.len());
    let mut rest = line.as_str();
    while let Some(open) = rest.find('[') {
        let link = rest[open..].find("](").and_then(|middle| {
            let end = rest[open + middle..].find(')')?;
            Some((open + middle, open + middle + end))
        });
        match link {
            Some((middle, end)) => {
                out.push_str(&rest[..open]);
                out.push_str(&rest[open + 1..middle]);
                rest = &rest[end + 1..];
            }
            None => break,
        }
    }
    out.push_str(rest);
    out
}

/// Puts words into lines; `next` begins every line after the first.
fn wrap(text: &str, width: i32, tone: Tone, next: &str, out: &mut Vec<(Tone, String)>) {
    let lead: String = text.chars().take_while(|c| *c == ' ').collect();
    let mut line = lead;
    let mut used = font::width(&line);
    let mut empty = true;
    for word in text.split_whitespace() {
        let w = font::width(word);
        if !empty && used + 4 + w > width {
            out.push((tone, std::mem::replace(&mut line, next.to_string())));
            empty = true;
        }
        if !empty {
            line.push(' ');
        }
        if w > width {
            // A word longer than a line: a path or an address.
            for c in word.chars() {
                line.push(c);
                if font::width(&line) > width {
                    line.pop();
                    out.push((tone, std::mem::replace(&mut line, next.to_string())));
                    line.push(c);
                }
            }
        } else {
            line.push_str(word);
        }
        used = font::width(&line);
        empty = false;
    }
    out.push((tone, line));
}

/// Addresses in the text. The text may come from anywhere, so odd ones are left out.
fn urls(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let end = |c: char| c.is_whitespace() || "<>\"'`)]}|\\*".contains(c) || c.is_control();
    let mut rest = text;
    while let Some(at) = rest.find("https://") {
        rest = &rest[at..];
        let len = rest.find(end).unwrap_or(rest.len());
        let url = rest[..len].trim_end_matches(['.', ',', ';', ':', '!', '?']);
        if url.len() <= LONGEST_URL && host_of(url).is_some() && !out.iter().any(|u| u == url) {
            out.push(url.to_string());
        }
        if out.len() == MOST_URLS {
            break;
        }
        rest = &rest[len.max("https://".len())..];
    }
    out
}

/// The site of an address. `None` for anything that could pretend to be another site: a
/// name before `@`, letters that only look Latin, percent signs.
fn host_of(url: &str) -> Option<&str> {
    let rest = url.strip_prefix("https://")?;
    let host = rest.split(['/', '?', '#', '\\']).next()?;
    let plain = |b: u8| b.is_ascii_alphanumeric() || b"-.:".contains(&b);
    (host.contains('.') && !host.starts_with('.') && host.bytes().all(plain)).then_some(host)
}

/// A short, true name of an address: `PR owner/repo#12` or the site and the last part.
fn name_of(url: &str) -> String {
    let host = host_of(url).unwrap_or_default();
    let rest = &url["https://".len() + host.len()..];
    let path = rest.split(['?', '#']).next().unwrap_or_default();
    let parts: Vec<&str> = path.split('/').filter(|p| !p.is_empty()).collect();
    // `..` would lead somewhere else than the name says.
    let honest = parts
        .iter()
        .all(|p| *p != "." && *p != ".." && !p.contains(['%', '\\']));
    let number = |n: &str| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit());
    if host == "github.com" && honest {
        match parts[..] {
            [owner, repo, "pull", n, ..] if number(n) => return format!("PR {owner}/{repo}#{n}"),
            [owner, repo, "issues", n, ..] if number(n) => return format!("{owner}/{repo}#{n}"),
            _ => {}
        }
    }
    // The end of a long name is the part that counts.
    let site = match host.char_indices().rev().nth(MOST_OF_HOST) {
        Some((at, _)) => format!("…{}", &host[at + 1..]),
        None => host.to_string(),
    };
    match parts.last() {
        Some(last) if honest => format!("{site} … {last}"),
        _ => site,
    }
}

fn paths(text: &str, folder: &str) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = Vec::new();
    let edge = |c: char| c.is_whitespace() || "`\"'()[]<>|*,;".contains(c);
    let words = text.split(edge).filter(|w| could_be_path(w));
    for word in words.take(MOST_LOOKS) {
        let word = word.trim_end_matches(['.', ':', '!', '?']);
        if let Some(path) = existing(word, folder)
            && !out.contains(&path)
        {
            out.push(path);
            if out.len() == MOST_LINKS {
                break;
            }
        }
    }
    out
}

fn could_be_path(word: &str) -> bool {
    // Two slashes at the start mean another computer: never touch the network.
    word.len() >= 4 && word.contains(['/', '\\']) && !word.contains("://") && !is_remote(word)
}

/// The path a word names, if there is such a file on this computer.
fn existing(word: &str, folder: &str) -> Option<PathBuf> {
    if !could_be_path(word) || is_remote(folder) {
        return None;
    }
    let word = word.replace("%20", " ");
    // `file.rs:12` and `file.rs:12:5` name a line.
    let mut name = word.as_str();
    while let Some((before, number)) = name.rsplit_once(':') {
        if number.is_empty() || !number.bytes().all(|b| b.is_ascii_digit()) {
            break;
        }
        name = before;
    }
    let path = Path::new(name);
    let full = if path.is_absolute() {
        path.to_path_buf()
    } else if path.has_root() || folder.is_empty() {
        return None;
    } else {
        Path::new(folder).join(path)
    };
    // One look for the name, with everything like `..` resolved.
    let full = std::path::absolute(&full).ok()?;
    (crate::open::is_on_local_disk(&full) && is_plainly_there(&full)).then_some(full)
}

/// It exists, and no part of the way is a link that could lead to another computer. The
/// way is walked from the disk on: to look at a file behind a link is to follow the link.
fn is_plainly_there(path: &Path) -> bool {
    let mut way: Vec<&Path> = path.ancestors().filter(|p| p.parent().is_some()).collect();
    way.reverse();
    way.into_iter()
        .all(|p| std::fs::symlink_metadata(p).is_ok_and(|m| !m.file_type().is_symlink()))
}

fn is_remote(path: &str) -> bool {
    path.starts_with("\\\\") || path.starts_with("//")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn links_are_found_and_named() {
        let text = "Done: https://github.com/ann/bakery/pull/12. See \
            [the page](https://example.org/a/b), again https://github.com/ann/bakery/pull/12 \
            and http://plain.example/x or file:///c:/x";
        let report = Report::new(text, "");
        let labels: Vec<&str> = report.links.iter().map(Link::label).collect();
        assert_eq!(labels, ["PR ann/bakery#12", "example.org … b"]);
        assert!(report.links.iter().all(
            |l| matches!(l, Link::Web { url, .. } if url.starts_with("https://") && !url.ends_with('.'))
        ));
    }

    #[test]
    fn names_of_links_tell_the_truth() {
        let name = |url: &str| {
            let report = Report::new(url, "");
            report.links.first().map(|l| l.label().to_string())
        };
        let same = |url: &str, label: &str| assert_eq!(name(url).as_deref(), Some(label), "{url}");
        same("https://github.com/a/b/pull/12/files", "PR a/b#12");
        same(
            "https://github.com/a/b/pull/12/../../../../login",
            "github.com",
        );
        same("https://github.com/a/b/pull/12/%2e%2e/x", "github.com");
        same("https://github.com?a/b/pull/1", "github.com");
        same(
            "https://github.com.evil.example/a/b/pull/1",
            "github.com.evil.example … 1",
        );
        let long = format!(
            "https://github.com-{}.evil.example/x",
            "pull-request-".repeat(6)
        );
        assert!(name(&long).is_some_and(|n| n.contains(".evil.example … x")));
        for bad in [
            "https://github.com@evil.example/a/b/pull/1",
            "https://g\u{456}thub.com/a/b/pull/1",
            "https://%67ithub.com/x",
            "https://localhost/x",
            "https://",
        ] {
            assert_eq!(name(bad), None, "{bad}");
        }
    }

    #[test]
    fn hostile_texts_cost_little() {
        let began = std::time::Instant::now();
        let report = Report::new(&"https://".repeat(25_000), "C:/");
        assert!(report.links.is_empty());
        let report = Report::new(
            &"a/b.c ".repeat(30_000),
            &std::env::temp_dir().to_string_lossy(),
        );
        assert!(report.links.is_empty());
        assert!(began.elapsed().as_secs() < 3);
    }

    #[test]
    fn a_pull_request_is_found_behind_many_links() {
        let mut text: String = (0..30)
            .map(|n| format!("https://docs.example.org/{n} "))
            .collect();
        text.push_str("https://github.com/ann/bakery/pull/12");
        let report = Report::new(&text, "");
        assert_eq!(report.links.len(), MOST_LINKS);
        assert_eq!(report.links[0].label(), "PR ann/bakery#12");
    }

    #[test]
    fn nothing_behind_a_link_is_touched() -> std::io::Result<()> {
        let dir = std::env::temp_dir().join(format!("guild-links-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("real"))?;
        std::fs::write(dir.join("real/a.md"), "x")?;
        #[cfg(unix)]
        std::os::unix::fs::symlink(dir.join("real"), dir.join("docs"))?;
        #[cfg(windows)]
        std::process::Command::new("cmd.exe")
            .args(["/c", "mklink", "/J", "docs", "real"])
            .current_dir(&dir)
            .stdout(std::process::Stdio::null())
            .status()?;
        assert!(dir.join("docs/a.md").exists(), "the link works");
        let report = Report::new("real/a.md docs/a.md docs", &dir.to_string_lossy());
        let labels: Vec<&str> = report.links.iter().map(Link::label).collect();
        std::fs::remove_dir_all(&dir)?;
        assert_eq!(labels, ["a.md"]);
        Ok(())
    }

    #[test]
    fn only_existing_files_are_offered() -> std::io::Result<()> {
        let dir = std::env::temp_dir().join(format!("guild-report-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("src"))?;
        std::fs::write(dir.join("src/oven.rs"), "x")?;
        let text =
            "Changed `src/oven.rs:12`, src/none.rs and \\\\server\\share\\a.txt, //host/b.txt";
        let report = Report::new(text, &dir.to_string_lossy());
        let labels: Vec<&str> = report.links.iter().map(Link::label).collect();
        assert_eq!(labels, ["oven.rs"]);
        assert!(Report::new(text, "\\\\server\\share").links.is_empty());
        std::fs::remove_dir_all(dir)
    }

    #[test]
    fn markdown_becomes_plain_lines() {
        let text = "## Result\n\n**Two** things:\n- first `one`\n- [second](https://a.example/x)\n```\nlet x = 1;\n```";
        let lines = Report::new(text, "").lines(300);
        let has = |tone, text: &str| lines.contains(&(tone, text.to_string()));
        assert!(has(Tone::Heading, "Result"));
        assert!(has(Tone::Plain, "Two things:"));
        assert!(has(Tone::Plain, "• first one"));
        assert!(has(Tone::Plain, "• second"));
        assert!(has(Tone::Code, "let x = 1;"));
    }

    #[test]
    fn long_text_fits_the_sheet() {
        let text = format!("{} {}", "слово ".repeat(60), "x".repeat(400));
        let lines = Report::new(&text, "").lines(200);
        assert!(lines.len() > 5);
        assert!(lines.iter().all(|(_, l)| font::width(l) <= 200));
    }
}
