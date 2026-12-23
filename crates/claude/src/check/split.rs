//! Splits a shell line into simple commands and words. Understands enough of Bash
//! and PowerShell to keep quoted text, comments and here-documents apart from
//! command words; it is not a shell.

/// What stands after a command.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Next {
    /// `&&`
    And,
    /// `||`
    Or,
    /// `|`
    Pipe,
    /// `&`
    Background,
    /// `;` or a new line.
    #[default]
    Then,
    /// The end of a group. An operator after it belongs to the group.
    Close,
}

#[derive(Debug, Default)]
pub struct Command {
    pub words: Vec<String>,
    pub next: Next,
}

#[derive(Default)]
struct Splitter {
    commands: Vec<Command>,
    words: Vec<String>,
    word: String,
    in_word: bool,
    /// The next word is the target of a redirection.
    redirected: bool,
    /// Terminators of here-documents that start on the next line.
    heredocs: Vec<String>,
}

impl Splitter {
    fn push(&mut self, c: char) {
        self.word.push(c);
        self.in_word = true;
    }

    fn end_word(&mut self) {
        if self.in_word && !std::mem::take(&mut self.redirected) {
            self.words.push(std::mem::take(&mut self.word));
        }
        self.word.clear();
        self.in_word = false;
    }

    fn end_command(&mut self, next: Next) {
        self.end_word();
        self.redirected = false;
        if !self.words.is_empty() {
            let words = std::mem::take(&mut self.words);
            self.commands.push(Command { words, next });
        } else if let Some(last) = self.commands.last_mut()
            && last.next == Next::Close
        {
            last.next = next;
        }
    }
}

pub fn commands(text: &str) -> Vec<Command> {
    let mut s = Splitter::default();
    let mut rest = text;
    while let Some(c) = rest.chars().next() {
        rest = after(rest, c.len_utf8());
        match c {
            '\'' | '"' => rest = quoted(&mut s, c, rest),
            '\\' => match rest.chars().next() {
                Some('\n') => rest = after(rest, 1),
                Some('\r') => rest = after(rest, 2),
                Some(q @ ('"' | '\'' | ' ' | '$' | '`')) => {
                    s.push(q);
                    rest = after(rest, 1);
                }
                // A Windows path.
                _ => s.push('\\'),
            },
            // PowerShell's line continuation, else a command substitution.
            '`' if rest.starts_with(['\n', '\r']) => {
                rest = rest.trim_start_matches('\r');
                rest = after(rest, 1);
            }
            '#' if !s.in_word => rest = from_newline(rest),
            '\n' => {
                s.end_command(Next::Then);
                for end in std::mem::take(&mut s.heredocs) {
                    rest = after_heredoc(rest, &end);
                }
            }
            '<' if rest.starts_with('<') && !rest.starts_with("<<") => {
                s.end_word();
                rest = heredoc(&mut s, after(rest, 1));
            }
            '<' => {
                s.end_word();
                rest = rest.trim_start_matches('<');
                s.redirected = true;
            }
            '>' => {
                // `2>` and `&>`: the number is not a word of the command.
                if s.word
                    .chars()
                    .all(|c| c.is_ascii_digit() || c == '&' || c == '*')
                {
                    s.word.clear();
                    s.in_word = false;
                }
                s.end_word();
                rest = rest.trim_start_matches('>');
                rest = rest.strip_prefix('&').unwrap_or(rest);
                s.redirected = true;
            }
            '&' if rest.starts_with('>') => s.push('&'),
            '{' | '}' if s.in_word => s.push(c),
            '(' if s.word.ends_with('$') => {
                s.word.pop();
                s.in_word = !s.word.is_empty();
                s.end_command(Next::Then);
            }
            '&' | '|' if rest.starts_with(c) => {
                rest = after(rest, 1);
                s.end_command(if c == '&' { Next::And } else { Next::Or });
            }
            '|' => s.end_command(Next::Pipe),
            '&' => s.end_command(Next::Background),
            ')' | '}' => s.end_command(Next::Close),
            ';' | '(' | '{' | '`' => s.end_command(Next::Then),
            c if c.is_whitespace() => s.end_word(),
            c => s.push(c),
        }
    }
    s.end_command(Next::Close);
    s.commands
}

fn after(text: &str, bytes: usize) -> &str {
    text.get(bytes..).unwrap_or_default()
}

fn from_newline(text: &str) -> &str {
    text.find('\n').map_or("", |at| after(text, at))
}

/// Reads up to the closing quote; the content stays one word.
fn quoted<'a>(s: &mut Splitter, quote: char, text: &'a str) -> &'a str {
    if s.word == "@" && text.trim_start_matches('\r').starts_with('\n') {
        // PowerShell's here-string ends with a quote and `@` at the start of a line.
        s.word.clear();
        let end = format!("\n{quote}@");
        return text.find(&end).map_or("", |at| after(text, at + end.len()));
    }
    s.in_word = true;
    let mut chars = text.char_indices();
    while let Some((at, c)) = chars.next() {
        if c == quote {
            return after(text, at + 1);
        }
        if c == '\\' && quote == '"' && after(text, at + 1).starts_with(['"', '\\']) {
            if let Some((_, escaped)) = chars.next() {
                s.word.push(escaped);
            }
        } else {
            s.word.push(c);
        }
    }
    ""
}

/// Remembers the terminator of `<<'EOF'`; the text starts on the next line.
fn heredoc<'a>(s: &mut Splitter, text: &'a str) -> &'a str {
    let text = text.strip_prefix('-').unwrap_or(text);
    let text = text.trim_start_matches([' ', '\t']);
    let quote = text.chars().next().filter(|c| matches!(c, '\'' | '"'));
    let (end, rest) = match quote {
        Some(q) => {
            let inner = after(text, 1);
            let close = inner.find(q).unwrap_or(inner.len());
            (inner.get(..close), after(inner, close + 1))
        }
        None => {
            let stop = |c: char| c.is_whitespace() || matches!(c, ';' | '|' | '&' | ')' | '>');
            let close = text.find(stop).unwrap_or(text.len());
            (text.get(..close), after(text, close))
        }
    };
    if let Some(end) = end.filter(|e| !e.is_empty()) {
        s.heredocs.push(end.to_owned());
    }
    rest
}

fn after_heredoc<'a>(text: &'a str, end: &str) -> &'a str {
    let mut rest = text;
    while !rest.is_empty() {
        let (line, tail) = rest.split_once('\n').unwrap_or((rest, ""));
        rest = tail;
        if line.trim() == end {
            break;
        }
    }
    rest
}
