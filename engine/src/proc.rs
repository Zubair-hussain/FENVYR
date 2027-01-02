//! Running external tools with a time limit, and finding where they live.

use crate::watchdog;
use anyhow::{bail, Context, Result};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

pub struct Output { pub ok: bool, pub stdout: String, pub stderr: String, pub timed_out: bool }

/// Looks on PATH, then in the default install folders of the Rust and Go
/// toolchains, which are often installed without being added to PATH.
pub fn which(tool: &str) -> Option<PathBuf> {
    let exe = if cfg!(windows) { format!("{tool}.exe") } else { tool.to_string() };
    let mut dirs: Vec<PathBuf> = std::env::var_os("PATH").map(|p| std::env::split_paths(&p).collect()).unwrap_or_default();
    if let Some(h) = home() {
        dirs.push(h.join(".cargo/bin"));
        if let Ok(rd) = std::fs::read_dir(h.join("sdk")) { dirs.extend(rd.flatten().map(|e| e.path().join("bin"))); }
    }
    dirs.push(app_dir().join("runtime"));
    dirs.push("C:/Program Files/Go/bin".into());
    // A program started from the Mac desktop does not get the PATH of the terminal.
    dirs.extend(["/usr/local/go/bin", "/opt/homebrew/bin", "/usr/local/bin"].map(PathBuf::from));
    // Relative PATH entries are skipped: they would resolve inside the project
    // being checked, which could then supply its own "node.exe".
    dirs.into_iter().filter(|d| d.is_absolute()).map(|d| d.join(&exe)).find(|p| p.is_file())
}

pub fn home() -> Option<PathBuf> {
    std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" }).map(PathBuf::from)
}

/// Settings and models. FENVYR_HOME overrides the default ~/.fenvyr.
pub fn app_dir() -> PathBuf {
    std::env::var_os("FENVYR_HOME").map(PathBuf::from).or_else(|| home().map(|h| h.join(".fenvyr"))).unwrap_or_else(|| ".fenvyr-home".into())
}

pub fn run(cmd: &mut Command, dir: &Path, input: Option<&str>, limit: Duration) -> Result<Output> {
    watchdog::hide_secrets(cmd);
    run_with_secrets(cmd, dir, input, limit)
}

/// For a command the user typed: their tests may need the keys in their environment.
pub fn run_with_secrets(cmd: &mut Command, dir: &Path, input: Option<&str>, limit: Duration) -> Result<Output> {
    let name = cmd.get_program().to_string_lossy().into_owned();
    cmd.current_dir(dir).stdin(if input.is_some() { Stdio::piped() } else { Stdio::null() }).stdout(Stdio::piped()).stderr(Stdio::piped());
    no_window(cmd);
    own_group(cmd);
    let mut child = cmd.spawn().with_context(|| format!("cannot start {name}"))?;
    let _job = tie_to_us(&child);
    let guard = watchdog::guard(&child, watchdog::Kind::Tool, true);
    let (mut so, mut se) = (child.stdout.take().unwrap(), child.stderr.take().unwrap());
    let a = std::thread::spawn(move || { let mut b = vec![]; let _ = so.read_to_end(&mut b); b });
    let b = std::thread::spawn(move || { let mut b = vec![]; let _ = se.read_to_end(&mut b); b });
    if let (Some(text), Some(mut si)) = (input, child.stdin.take()) {
        let text = text.to_string();
        std::thread::spawn(move || { let _ = si.write_all(text.as_bytes()); });
    }
    let start = Instant::now();
    let mut timed_out = false;
    let ok = loop {
        if let Some(s) = child.try_wait()? { break s.success(); }
        if guard.stopped().is_some() { break false; }
        if start.elapsed() > limit + guard.rested() { timed_out = true; break false; }
        std::thread::sleep(Duration::from_millis(10));
    };
    if timed_out || guard.stopped().is_some() {
        // Grandchildren must end too, or they keep the pipes open.
        drop(_job);
        end_group(&child);
        let _ = child.kill();
        let _ = child.wait();
    }
    if let Some(why) = guard.stopped() { bail!("{why}"); }
    let text = |h: std::thread::JoinHandle<Vec<u8>>| String::from_utf8_lossy(&h.join().unwrap_or_default()).into_owned();
    Ok(Output { ok, stdout: text(a), stderr: text(b), timed_out })
}

#[cfg(windows)]
use windows_sys::Win32::System::Threading::{BELOW_NORMAL_PRIORITY_CLASS, CREATE_NO_WINDOW};

/// For heavy work. Your other programs get the processor first.
#[cfg(windows)]
pub fn no_window(cmd: &mut Command) {
    use std::os::windows::process::CommandExt;
    cmd.creation_flags(CREATE_NO_WINDOW | BELOW_NORMAL_PRIORITY_CLASS);
}
#[cfg(not(windows))]
pub fn no_window(_: &mut Command) {}

/// For a small program that mostly waits, such as curl. At the low priority of heavy
/// work it got no turn for half a minute while other programs were busy.
#[cfg(windows)]
pub fn helper(cmd: &mut Command) {
    use std::os::windows::process::CommandExt;
    cmd.creation_flags(CREATE_NO_WINDOW);
}
#[cfg(not(windows))]
pub fn helper(_: &mut Command) {}

/// Outside Windows a program and all it starts share a group that can be ended at once.
#[cfg(unix)]
pub fn own_group(cmd: &mut Command) { std::os::unix::process::CommandExt::process_group(cmd, 0); }
#[cfg(unix)]
pub fn end_group(child: &Child) {
    let _ = Command::new("kill").args(["-9", "--", &format!("-{}", child.id())]).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status();
}
#[cfg(not(unix))]
pub fn own_group(_: &mut Command) {}
#[cfg(not(unix))]
pub fn end_group(_: &Child) {}

/// The command that downloads the models, for messages.
pub const SETUP: &str = if cfg!(windows) { r"scripts\setup.ps1" } else { "scripts/setup.sh" };

/// Windows does not end child processes with their parent. A job object does,
/// so a crash never leaves a model server holding gigabytes of memory.
#[cfg(windows)]
pub struct Job(windows_sys::Win32::Foundation::HANDLE);
#[cfg(windows)]
unsafe impl Send for Job {}
#[cfg(windows)]
impl Drop for Job { fn drop(&mut self) { unsafe { windows_sys::Win32::Foundation::CloseHandle(self.0); } } }
#[cfg(windows)]
pub fn tie_to_us(child: &Child) -> Option<Job> {
    use std::os::windows::io::AsRawHandle;
    use windows_sys::Win32::System::JobObjects::*;
    unsafe {
        let h = CreateJobObjectW(std::ptr::null(), std::ptr::null());
        if h.is_null() { return None; }
        let job = Job(h);
        let mut info: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = std::mem::zeroed();
        info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
        let set = SetInformationJobObject(h, JobObjectExtendedLimitInformation, &info as *const _ as *const _, std::mem::size_of_val(&info) as u32);
        (set != 0 && AssignProcessToJobObject(h, child.as_raw_handle() as _) != 0).then_some(job)
    }
}
#[cfg(not(windows))]
pub struct Job;
#[cfg(not(windows))]
pub fn tie_to_us(_: &Child) -> Option<Job> { None }

#[cfg(test)]
mod tests {
    use super::*;

    /// A stuck program that started another one must not hold everything up.
    #[test] fn a_time_limit_also_ends_what_the_program_started() {
        let mut c = if cfg!(windows) { let mut c = Command::new("cmd"); c.args(["/c", "ping -n 30 127.0.0.1"]); c }
            else { let mut c = Command::new("sh"); c.args(["-c", "sleep 30; echo late"]); c };
        let start = Instant::now();
        let o = run(&mut c, Path::new("."), None, Duration::from_millis(500)).unwrap();
        assert!(o.timed_out && !o.ok);
        assert!(start.elapsed() < Duration::from_secs(10), "waited {:?}", start.elapsed());
    }
}
