//! Is the process of a session file still there? A crash leaves the file behind.

use guild_core::event::Millis;

/// Tells whether the process with this number still runs and is the one that wrote the
/// session: numbers are used again. The time is when the session started.
pub type Probe = Box<dyn Fn(u32, Option<Millis>) -> bool + Send>;

/// A session is written a few seconds after its process started, never before. The
/// slack is for a corrected clock.
#[cfg(windows)]
const SLACK: Millis = 5_000;

#[cfg(windows)]
#[allow(unsafe_code)]
pub fn is_alive(pid: u32, started: Option<Millis>) -> bool {
    use windows_sys::Win32::Foundation::{
        CloseHandle, ERROR_INVALID_PARAMETER, FILETIME, GetLastError, STILL_ACTIVE,
    };
    use windows_sys::Win32::System::Threading::{
        GetExitCodeProcess, GetProcessTimes, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION,
    };
    /// 1601-01-01 to 1970-01-01 in milliseconds.
    const EPOCH: i64 = 11_644_473_600_000;

    // SAFETY: takes no pointers.
    let process = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) };
    if process.is_null() {
        // Any other refusal means that there is somebody who refuses.
        // SAFETY: takes nothing.
        return unsafe { GetLastError() } != ERROR_INVALID_PARAMETER;
    }
    let mut code = 0;
    let zero = FILETIME {
        dwLowDateTime: 0,
        dwHighDateTime: 0,
    };
    let (mut created, mut other) = (zero, [zero; 3]);
    let [exited, kernel, user] = &mut other;
    // SAFETY: the handle is open, and all the places live until the calls return.
    let (coded, timed) = unsafe {
        let coded = GetExitCodeProcess(process, &mut code);
        let timed = GetProcessTimes(process, &mut created, exited, kernel, user);
        CloseHandle(process);
        (coded != 0, timed != 0)
    };
    if coded && code != STILL_ACTIVE as u32 {
        return false;
    }
    let ticks = (i64::from(created.dwHighDateTime) << 32) | i64::from(created.dwLowDateTime);
    let created = ticks / 10_000 - EPOCH;
    !timed || started.is_none_or(|started| created <= started + SLACK)
}

#[cfg(target_os = "linux")]
pub fn is_alive(pid: u32, _: Option<Millis>) -> bool {
    std::path::Path::new("/proc").join(pid.to_string()).exists()
}

/// Not known here, so the files are believed.
#[cfg(not(any(windows, target_os = "linux")))]
pub fn is_alive(_: u32, _: Option<Millis>) -> bool {
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    fn now() -> Millis {
        jiff::Timestamp::now().as_millisecond()
    }

    #[test]
    fn this_test_is_alive_and_its_child_is_not() -> std::io::Result<()> {
        assert!(is_alive(std::process::id(), Some(now())));
        assert!(is_alive(std::process::id(), None));
        let shell = if cfg!(windows) { "cmd.exe" } else { "true" };
        let mut command = std::process::Command::new(shell);
        if cfg!(windows) {
            command.args(["/c", "exit"]);
        }
        let mut child = command.spawn()?;
        let pid = child.id();
        child.wait()?;
        if cfg!(windows) {
            // The handle in `child` keeps the number from being used again.
            assert!(!is_alive(pid, Some(now())));
        }
        Ok(())
    }

    #[cfg(windows)]
    #[test]
    fn a_number_used_again_is_somebody_else() {
        let long_ago = now() - 24 * 3_600_000;
        assert!(!is_alive(std::process::id(), Some(long_ago)));
    }
}
