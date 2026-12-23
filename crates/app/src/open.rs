//! Everything that leaves the window: opening a chat, a page, a folder. Called only for
//! a click of the person, with addresses the app has checked or built itself.

use std::path::{Path, PathBuf};

use guild_core::event::Door;

/// The desktop app opens an existing chat by this address. Not documented for users;
/// checked on 2026-12-24 with version 19.56994 of the app.
const CHAT: &str = "claude://claude.ai/epitaxy/";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Target {
    Chat(Door),
    /// An `https://` page.
    Web(String),
    /// Shows the file in its folder.
    File(PathBuf),
}

pub fn open(target: &Target) -> Result<(), String> {
    match target {
        Target::Chat(Door::App(id)) => address(&chat_address(id).ok_or("bad chat id")?),
        Target::Chat(Door::Background(id)) => attach(id),
        Target::Chat(Door::Closed | Door::Terminal) => Err("nowhere to go".to_string()),
        Target::Web(url) if url.starts_with("https://") => address(url),
        Target::Web(_) => Err("only https pages are opened".to_string()),
        Target::File(path) => show(path),
    }
}

/// The address of a chat, if the id looks like one: `local_` and a UUID.
fn chat_address(id: &str) -> Option<String> {
    let uuid = id.strip_prefix("local_")?;
    let good = uuid.len() == 36 && uuid.bytes().all(|b| b.is_ascii_hexdigit() || b == b'-');
    good.then(|| format!("{CHAT}{id}"))
}

/// Ids of background sessions are short hexadecimal numbers.
pub fn is_session_id(id: &str) -> bool {
    (4..=36).contains(&id.len()) && id.bytes().all(|b| b.is_ascii_hexdigit() || b == b'-')
}

/// Opens a background session in a terminal window of its own.
fn attach(id: &str) -> Result<(), String> {
    if !is_session_id(id) {
        return Err("bad session id".to_string());
    }
    let mut command = std::process::Command::new("claude");
    command.args(["attach", id]);
    new_console(&mut command);
    command.spawn().map(drop).map_err(|e| e.to_string())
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
