#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

use std::process::ExitCode;

use agent_guild::args::{self, Parsed};
use agent_guild::{host, shot};
use guild_kit::Lang;

fn main() -> ExitCode {
    attach_console();
    let args = match args::parse(std::env::args().skip(1)) {
        Ok(Parsed::Run(args)) => args,
        Ok(Parsed::Say(text)) => {
            println!("{text}");
            return ExitCode::SUCCESS;
        }
        Err(problem) => {
            eprintln!("agent-guild: {problem}");
            return ExitCode::from(2);
        }
    };
    let lang = args.lang.unwrap_or_else(system_language);
    let result = if args.shot.is_some() || args.gif.is_some() {
        shot::draw(&args, lang).map_err(|e| e.to_string())
    } else {
        host::run(&args, lang)
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(problem) => {
            eprintln!("agent-guild: {problem}");
            ExitCode::FAILURE
        }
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
/// `--help` and errors go there.
#[cfg(windows)]
#[allow(unsafe_code)]
fn attach_console() {
    use windows_sys::Win32::System::Console::{ATTACH_PARENT_PROCESS, AttachConsole};
    // SAFETY: takes no pointers; failing (no parent console) changes nothing.
    unsafe {
        AttachConsole(ATTACH_PARENT_PROCESS);
    }
}

#[cfg(not(windows))]
fn attach_console() {}
