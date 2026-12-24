//! Everything that leaves the window: opening a chat, a page, a folder. Called only for
//! a click of the person, with addresses the app has checked or built itself.

use std::path::{Path, PathBuf};

use guild_core::event::Door;

/// The desktop app opens an existing chat by this address. Not documented for users;
/// checked on 2026-12-24 with version 19.56994 of the app.
const CHAT: &str = "claude://claude.ai/epitaxy/";

/// Opens a new chat in a folder with the text filled in. Documented; the desktop app asks
/// about the folder, and nothing is sent until the person presses Enter there.
const NEW_CHAT: &str = "claude://code/new";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Target {
    /// A new chat with a task filled in.
    NewChat {
        folder: String,
        text: String,
    },
    Chat(Door),
    /// An `https://` page.
    Web(String),
    /// Shows the file in its folder.
    File(PathBuf),
}

/// Why something was not opened. The words for the person are in `text.rs`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Problem {
    FolderGone,
    /// Claude Code is not among the programs.
    NoClaude,
    Other(String),
}

impl From<String> for Problem {
    fn from(why: String) -> Self {
        Problem::Other(why)
    }
}

pub fn open(target: &Target) -> Result<(), Problem> {
    match target {
        Target::Chat(Door::App(id)) => {
            let link = chat_address(id).ok_or_else(|| "bad chat id".to_string())?;
            address(&link)?;
        }
        Target::Chat(Door::Background(id)) => attach(id)?,
        Target::Chat(Door::Closed | Door::Terminal) => Err("nowhere to go".to_string())?,
        Target::NewChat { folder, text } => {
            if !Path::new(folder).is_dir() {
                return Err(Problem::FolderGone);
            }
            address(&new_chat_address(folder, text))?;
        }
        Target::Web(url) if url.starts_with("https://") => address(url)?,
        Target::Web(_) => Err("only https pages are opened".to_string())?,
        Target::File(path) => show(path)?,
    }
    Ok(())
}

/// The address of a chat, if the id looks like one: `local_` and a UUID.
fn chat_address(id: &str) -> Option<String> {
    let uuid = id.strip_prefix("local_")?;
    let good = uuid.len() == 36 && uuid.bytes().all(|b| b.is_ascii_hexdigit() || b == b'-');
    good.then(|| format!("{CHAT}{id}"))
}

fn new_chat_address(folder: &str, text: &str) -> String {
    format!("{NEW_CHAT}?folder={}&q={}", encoded(folder), encoded(text))
}

/// Percent-encoding of everything that is not a plain letter, digit or one of `-_.~`.
fn encoded(text: &str) -> String {
    let mut out = String::with_capacity(text.len() * 3);
    for b in text.bytes() {
        if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) {
            out.push(char::from(b));
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

/// Ids of background sessions are short hexadecimal numbers.
pub fn is_session_id(id: &str) -> bool {
    (4..=36).contains(&id.len()) && id.bytes().all(|b| b.is_ascii_hexdigit() || b == b'-')
}

/// Opens a background session in a terminal window of its own.
fn attach(id: &str) -> Result<(), Problem> {
    if !is_session_id(id) {
        return Err("bad session id".to_string().into());
    }
    let folders = std::env::var_os("PATH").unwrap_or_default();
    let claude = find_claude(std::env::split_paths(&folders)).ok_or(Problem::NoClaude)?;
    let mut command = std::process::Command::new(claude);
    command.args(["attach", id]);
    new_console(&mut command);
    command.spawn().map(drop).map_err(|e| e.to_string())?;
    Ok(())
}

/// Claude Code in the folders for programs: an exe or, from npm, a script. The command
/// processor would look into the current folder first, whatever lies there.
fn find_claude(mut folders: impl Iterator<Item = PathBuf>) -> Option<PathBuf> {
    let names: &[&str] = if cfg!(windows) {
        &["claude.exe", "claude.cmd"]
    } else {
        &["claude"]
    };
    folders.find_map(|folder| {
        let mut files = names.iter().map(|name| folder.join(name));
        files.find(|file| folder.is_absolute() && file.is_file())
    })
}

#[cfg(windows)]
fn new_console(command: &mut std::process::Command) {
    use std::os::windows::process::CommandExt;
    const CREATE_NEW_CONSOLE: u32 = 0x10;
    command.creation_flags(CREATE_NEW_CONSOLE);
}

#[cfg(not(windows))]
fn new_console(_: &mut std::process::Command) {}

#[cfg(windows)]
fn show(path: &Path) -> Result<(), String> {
    use std::os::windows::process::CommandExt;
    // Explorer has its own rules for quotes; a path cannot contain any.
    let path = path.to_string_lossy();
    if path.contains('"') {
        return Err("bad path".to_string());
    }
    std::process::Command::new("explorer.exe")
        .raw_arg(format!("/select,\"{path}\""))
        .spawn()
        .map(drop)
        .map_err(|e| e.to_string())
}

#[cfg(not(windows))]
fn show(_: &Path) -> Result<(), String> {
    Err("not supported on this system".to_string())
}

/// Hands an address to the program that is registered for it.
#[cfg(windows)]
#[allow(unsafe_code)]
fn address(address: &str) -> Result<(), String> {
    use windows_sys::Win32::UI::Shell::ShellExecuteW;
    use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
    let wide = |s: &str| -> Vec<u16> { s.encode_utf16().chain([0]).collect() };
    let (verb, address) = (wide("open"), wide(address));
    // SAFETY: both strings end with a zero and live until the call returns.
    let result = unsafe {
        ShellExecuteW(
            std::ptr::null_mut(),
            verb.as_ptr(),
            address.as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            SW_SHOWNORMAL,
        )
    };
    // By its documentation everything above 32 is success.
    if result as isize > 32 {
        Ok(())
    } else {
        Err(format!("the system refused (code {})", result as isize))
    }
}

#[cfg(not(windows))]
fn address(_: &str) -> Result<(), String> {
    Err("not supported on this system".to_string())
}

/// The path is on a disk of this computer, not on a network drive.
#[cfg(windows)]
#[allow(unsafe_code)]
pub fn is_on_local_disk(path: &Path) -> bool {
    use std::path::{Component, Prefix};
    use windows_sys::Win32::Storage::FileSystem::GetDriveTypeW;
    // Values of the Windows headers.
    const REMOVABLE: u32 = 2;
    const FIXED: u32 = 3;
    let Some(Component::Prefix(prefix)) = path.components().next() else {
        return false;
    };
    let Prefix::Disk(letter) = prefix.kind() else {
        return false;
    };
    let root = [u16::from(letter), u16::from(b':'), u16::from(b'\\'), 0];
    // SAFETY: the string ends with a zero and lives until the call returns.
    let kind = unsafe { GetDriveTypeW(root.as_ptr()) };
    matches!(kind, REMOVABLE | FIXED)
}

#[cfg(not(windows))]
pub fn is_on_local_disk(_: &Path) -> bool {
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_real_chat_ids_become_addresses() {
        let good = "local_01234567-89ab-cdef-0123-456789abcdef";
        assert_eq!(chat_address(good), Some(format!("{CHAT}{good}")));
        for bad in [
            "",
            "local_",
            "01234567",
            "local_../../x",
            "local_0123 --flag",
        ] {
            assert_eq!(chat_address(bad), None, "{bad}");
        }
        assert!(is_session_id("d699fe1c"));
        assert!(!is_session_id("--help"));
        assert!(!is_session_id("a & b"));
    }

    #[test]
    fn claude_is_taken_only_from_the_folders_for_programs() -> std::io::Result<()> {
        let dir = std::env::temp_dir().join(format!("guild-path-{}", std::process::id()));
        let name = if cfg!(windows) {
            "claude.cmd"
        } else {
            "claude"
        };
        std::fs::create_dir_all(dir.join("bin"))?;
        std::fs::write(dir.join("bin").join(name), "")?;
        let folders = [PathBuf::from("."), dir.join("none"), dir.join("bin")];
        let found = find_claude(folders.into_iter());
        std::fs::remove_dir_all(&dir)?;
        assert_eq!(found, Some(dir.join("bin").join(name)));
        assert_eq!(find_claude([PathBuf::from("")].into_iter()), None);
        Ok(())
    }

    #[test]
    fn a_task_travels_safely_in_an_address() {
        let got = new_chat_address("C:\\my code", "Да & нет?\n#1 50%");
        assert_eq!(
            got,
            "claude://code/new?folder=C%3A%5Cmy%20code&q=\
             %D0%94%D0%B0%20%26%20%D0%BD%D0%B5%D1%82%3F%0A%231%2050%25"
        );
        let gone = Target::NewChat {
            folder: "C:/no/such/folder".to_string(),
            text: "x".to_string(),
        };
        assert_eq!(open(&gone), Err(Problem::FolderGone));
    }

    #[test]
    fn other_schemes_are_refused() {
        for url in [
            "http://a.example",
            "file:///c:/x",
            "claude://code/new",
            "calc.exe",
        ] {
            assert!(open(&Target::Web(url.to_string())).is_err(), "{url}");
        }
        assert!(open(&Target::Chat(Door::Closed)).is_err());
    }
}
