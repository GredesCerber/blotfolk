#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

use std::process::ExitCode;

use agent_guild::args::{self, Parsed};
use agent_guild::{host, shot};
use guild_kit::Lang;

fn main() -> ExitCode {
    let has_console = attach_console();
    let args = match args::parse(std::env::args().skip(1)) {
        Ok(Parsed::Run(args)) => args,
        Ok(Parsed::Say(text)) => {
            println!("{text}");
            return ExitCode::SUCCESS;
        }
        Err(problem) => {
            tell(&problem, has_console);
            return ExitCode::from(2);
        }
    };
    let lang = args.lang.unwrap_or_else(system_language);
    if args.shot.is_some() || args.gif.is_some() {
        return match shot::draw(&args, lang) {
            Ok(()) => ExitCode::SUCCESS,
            Err(problem) => {
                eprintln!("agent-guild: {problem}");
                ExitCode::FAILURE
            }
        };
    }
    // A window that just disappears tells nothing. The reading thread has its own way to
    // say that it stopped.
    std::panic::set_hook(Box::new(move |info| {
        if std::thread::current().name() == Some("main") {
            tell(&info.to_string(), has_console);
        } else {
            eprintln!("agent-guild: {info}");
        }
    }));
    match host::run(&args, lang) {
        Ok(()) => ExitCode::SUCCESS,
        Err(problem) => {
            tell(&problem, has_console);
            ExitCode::FAILURE
        }
    }
}

/// Reports a problem where the person can see it: in the terminal or in a small box.
fn tell(problem: &str, has_console: bool) {
    eprintln!("agent-guild: {problem}");
    if !has_console {
        message_box(problem);
    }
}

fn system_language() -> Lang {
    let russian = ["ru", "kk", "be", "uk"];
    match sys_locale::get_locale() {
        Some(name) if russian.iter().any(|l| name.starts_with(l)) => Lang::Ru,
        _ => Lang::En,
    }
}

/// A windowed program has no console of its own: when it was started from a terminal,
/// `--help` and errors go there. True when there is one.
#[cfg(windows)]
#[allow(unsafe_code)]
fn attach_console() -> bool {
    use windows_sys::Win32::System::Console::{ATTACH_PARENT_PROCESS, AttachConsole};
    // SAFETY: takes no pointers; failing (no parent console) changes nothing.
    unsafe { AttachConsole(ATTACH_PARENT_PROCESS) != 0 }
}

#[cfg(not(windows))]
fn attach_console() -> bool {
    true
}

#[cfg(windows)]
#[allow(unsafe_code)]
fn message_box(text: &str) {
    use windows_sys::Win32::UI::WindowsAndMessaging::{MB_ICONERROR, MessageBoxW};
    let wide = |s: &str| -> Vec<u16> { s.encode_utf16().chain([0]).collect() };
    let (text, title) = (wide(text), wide("Agent Guild"));
    // SAFETY: both strings end with a zero and live until the call returns.
    unsafe {
        MessageBoxW(
            std::ptr::null_mut(),
            text.as_ptr(),
            title.as_ptr(),
            MB_ICONERROR,
        );
    }
}

#[cfg(not(windows))]
fn message_box(_: &str) {}
