//! Everything that differs between Windows, Linux and macOS: reading how busy and
//! how hot the computer is, and slowing down or ending a program.

use super::circuits::{network::Connection, Reading};
use crate::proc::{helper, which};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::LazyLock;

pub use system::*;

/// Runs a small tool of the system and returns what it prints.
fn ask(exe: &Path, args: &[&str]) -> Option<String> {
    let mut c = Command::new(exe);
    c.args(args).stdin(Stdio::null()).stderr(Stdio::null());
    helper(&mut c);
    c.output().ok().filter(|o| o.status.success()).map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
}

/// Load and temperature of the busiest graphics card.
/// NVIDIA's tool is asked again each time: some drivers answer only the first
/// question of a run that repeats itself.
pub fn graphics() -> (Option<u32>, Option<u32>) {
    static NVIDIA: LazyLock<Option<PathBuf>> = LazyLock::new(|| which("nvidia-smi"));
    let nvidia = NVIDIA.as_ref().and_then(|exe| ask(exe, &["--query-gpu=utilization.gpu,temperature.gpu", "--format=csv,noheader,nounits"])).map(|t| nvidia(&t));
    nvidia.filter(|g| g.0.is_some() || g.1.is_some()).unwrap_or_else(other_graphics)
}

fn nvidia(text: &str) -> (Option<u32>, Option<u32>) {
    let column = |i: usize| text.lines().filter_map(|l| l.split(',').nth(i)?.trim().parse().ok()).max();
    (column(0), column(1))
}

/// Everything that can be read at once, without the processor and the graphics card.
pub fn rest_of(gallery: &Path) -> Reading {
    let (on_battery, battery) = battery();
    let place = gallery.ancestors().find(|p| p.is_dir());
    Reading { memory_free: memory_free(), cpu_heat: processor_heat(), disk_free_mb: place.and_then(disk_free_mb), battery, on_battery, ..Reading::default() }
}

/// Measures the processor between two calls: all programs, and only ours.
pub struct Meter { last: Option<Times> }
/// Busy time and time in total, in any unit, and our part of the busy time.
#[derive(Clone, Copy)]
pub struct Times { pub busy: u64, pub total: u64, pub ours: u64 }
impl Meter {
    pub fn new() -> Meter { Meter { last: times() } }
    pub fn read(&mut self) -> Option<(u32, u32)> {
        let (old, new) = (self.last?, times()?);
        let total = new.total.checked_sub(old.total).filter(|t| *t > 0)?;
        self.last = Some(new);
        let part = |a: u64, b: u64| (a.saturating_sub(b) * 100 / total).min(100) as u32;
        Some((part(new.busy, old.busy), part(new.ours, old.ours)))
    }
}

#[cfg(windows)]
mod system {
    use super::*;
    use std::net::{Ipv4Addr, Ipv6Addr};
    use std::os::windows::ffi::OsStrExt;
    use std::sync::OnceLock;
    use windows_sys::Win32::Foundation::{CloseHandle, FILETIME, HANDLE};
    use windows_sys::Win32::NetworkManagement::IpHelper::*;
    use windows_sys::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;
    use windows_sys::Win32::System::{JobObjects::*, Power::*, SystemInformation::*, Threading::*};

    #[link(name = "ntdll")]
    extern "system" {
        fn NtSuspendProcess(process: HANDLE) -> i32;
        fn NtResumeProcess(process: HANDLE) -> i32;
    }

    struct Owned(HANDLE);
    unsafe impl Send for Owned {}
    unsafe impl Sync for Owned {}
    impl Drop for Owned { fn drop(&mut self) { unsafe { CloseHandle(self.0); } } }

    /// A program of ours. The handle stays valid, so its number is never mistaken
    /// for a newer program's.
    pub struct Program { pid: u32, handle: Option<Owned> }
    impl Program {
        pub fn new(pid: u32, _group: bool) -> Program {
            let h = unsafe { OpenProcess(PROCESS_SUSPEND_RESUME | PROCESS_TERMINATE, 0, pid) };
            Program { pid, handle: (!h.is_null()).then_some(Owned(h)) }
        }
        pub fn pause(&self) -> bool { self.handle.as_ref().is_some_and(|h| unsafe { NtSuspendProcess(h.0) } >= 0) }
        pub fn resume(&self) { if let Some(h) = &self.handle { unsafe { NtResumeProcess(h.0); } } }
        pub fn end(&self) { if let Some(h) = &self.handle { unsafe { TerminateProcess(h.0, 1); } } }
        pub fn connections(&self) -> Vec<Connection> {
            let ours4 = table::<MIB_TCPROW_OWNER_PID>(2).into_iter().filter(|r| r.dwOwningPid == self.pid).map(|r| {
                let ip = |a: u32| Ipv4Addr::from(a.to_ne_bytes()).into();
                (ip(r.dwLocalAddr), (r.dwState != MIB_TCP_STATE_LISTEN as u32).then(|| ip(r.dwRemoteAddr)))
            });
            let ours6 = table::<MIB_TCP6ROW_OWNER_PID>(23).into_iter().filter(|r| r.dwOwningPid == self.pid).map(|r| {
                (Ipv6Addr::from(r.ucLocalAddr).into(), (r.dwState != MIB_TCP_STATE_LISTEN as u32).then(|| Ipv6Addr::from(r.ucRemoteAddr).into()))
            });
            ours4.chain(ours6).collect()
        }
    }

    /// All TCP connections of one kind: 2 is IPv4 and 23 is IPv6.
    fn table<Row: Copy>(family: u32) -> Vec<Row> {
        let mut size = 0u32;
        unsafe { GetExtendedTcpTable(std::ptr::null_mut(), &mut size, 0, family, TCP_TABLE_OWNER_PID_ALL, 0) };
        // New connections can appear between the two calls.
        size += 4096;
        let mut b = vec![0u32; size as usize / 4 + 1];
        if unsafe { GetExtendedTcpTable(b.as_mut_ptr().cast(), &mut size, 0, family, TCP_TABLE_OWNER_PID_ALL, 0) } != 0 { return vec![]; }
        // The rows follow the number of rows, and both kinds hold only whole u32.
        let fits = (b.len() - 1) * 4 / std::mem::size_of::<Row>();
        (0..(b[0] as usize).min(fits)).map(|i| unsafe { b.as_ptr().add(1).cast::<Row>().add(i).read_unaligned() }).collect()
    }

    /// Fenvyr puts itself into a job. All programs it starts are then in it too, and
    /// Windows itself keeps them below the limit. The name joins several windows of Fenvyr.
    static JOB: OnceLock<Option<Owned>> = OnceLock::new();

    pub fn behave(percent: u32) -> bool {
        let name: Vec<u16> = "Local\\FenvyrWatchdog\0".encode_utf16().collect();
        JOB.get_or_init(|| unsafe {
            let h = CreateJobObjectW(std::ptr::null(), name.as_ptr());
            if h.is_null() { return None; }
            let job = Owned(h);
            (AssignProcessToJobObject(h, GetCurrentProcess()) != 0).then_some(job)
        });
        limit_processor(percent)
    }

    pub fn limit_processor(percent: u32) -> bool {
        let Some(Some(job)) = JOB.get() else { return false };
        let info = JOBOBJECT_CPU_RATE_CONTROL_INFORMATION { ControlFlags: JOB_OBJECT_CPU_RATE_CONTROL_ENABLE | JOB_OBJECT_CPU_RATE_CONTROL_HARD_CAP, Anonymous: JOBOBJECT_CPU_RATE_CONTROL_INFORMATION_0 { CpuRate: percent.clamp(1, 100) * 100 } };
        unsafe { SetInformationJobObject(job.0, JobObjectCpuRateControlInformation, &info as *const _ as *const _, std::mem::size_of_val(&info) as u32) != 0 }
    }

    /// Windows limits the processor itself, so programs need no breaks for it.
    pub const LIMITS_PROCESSOR: bool = true;

    pub fn times() -> Option<Times> {
        let t = |f: FILETIME| (f.dwHighDateTime as u64) << 32 | f.dwLowDateTime as u64;
        unsafe {
            let (mut idle, mut kernel, mut user) = (std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            if GetSystemTimes(&mut idle, &mut kernel, &mut user) == 0 { return None; }
            let mut ours = 0;
            if let Some(Some(job)) = JOB.get() {
                let mut a: JOBOBJECT_BASIC_ACCOUNTING_INFORMATION = std::mem::zeroed();
                if QueryInformationJobObject(job.0, JobObjectBasicAccountingInformation, &mut a as *mut _ as *mut _, std::mem::size_of_val(&a) as u32, std::ptr::null_mut()) != 0 { ours = (a.TotalUserTime + a.TotalKernelTime) as u64; }
            }
            // The kernel's time includes the idle time.
            let total = t(kernel) + t(user);
            Some(Times { busy: total.saturating_sub(t(idle)), total, ours })
        }
    }

    pub fn memory_free() -> Option<u32> {
        let mut m: MEMORYSTATUSEX = unsafe { std::mem::zeroed() };
        m.dwLength = std::mem::size_of_val(&m) as u32;
        (unsafe { GlobalMemoryStatusEx(&mut m) } != 0 && m.ullTotalPhys > 0).then(|| (m.ullAvailPhys * 100 / m.ullTotalPhys) as u32)
    }

    pub fn disk_free_mb(p: &Path) -> Option<u64> {
        let w: Vec<u16> = p.as_os_str().encode_wide().chain([0]).collect();
        let mut free = 0;
        (unsafe { GetDiskFreeSpaceExW(w.as_ptr(), &mut free, std::ptr::null_mut(), std::ptr::null_mut()) } != 0).then_some(free >> 20)
    }

    pub fn battery() -> (bool, Option<u32>) {
        let mut s: SYSTEM_POWER_STATUS = unsafe { std::mem::zeroed() };
        if unsafe { GetSystemPowerStatus(&mut s) } == 0 { return (false, None); }
        (s.ACLineStatus == 0, (s.BatteryLifePercent <= 100).then_some(s.BatteryLifePercent as u32))
    }

    /// Windows tells the temperature of the processor only to administrators.
    pub fn processor_heat() -> Option<u32> { None }
    pub fn other_graphics() -> (Option<u32>, Option<u32>) { (None, None) }
}

#[cfg(unix)]
mod system {
    use super::*;

    pub struct Program { pid: i32, group: bool }
    impl Program {
        pub fn new(pid: u32, group: bool) -> Program { Program { pid: pid as i32, group } }
        fn send(&self, signal: i32) -> bool { self.pid > 1 && unsafe { libc::kill(if self.group { -self.pid } else { self.pid }, signal) } == 0 }
        pub fn pause(&self) -> bool { self.send(libc::SIGSTOP) }
        pub fn resume(&self) { self.send(libc::SIGCONT); }
        pub fn end(&self) { self.send(libc::SIGKILL); }

        #[cfg(target_os = "linux")]
        pub fn connections(&self) -> Vec<Connection> {
            let sockets: Vec<String> = std::fs::read_dir(format!("/proc/{}/fd", self.pid)).into_iter().flatten().flatten().filter_map(|e| std::fs::read_link(e.path()).ok())
                .filter_map(|l| Some(l.to_str()?.strip_prefix("socket:[")?.strip_suffix(']')?.to_string())).collect();
            ["tcp", "tcp6"].iter().flat_map(|t| crate::watchdog::circuits::network::from_proc(&std::fs::read_to_string(format!("/proc/{}/net/{t}", self.pid)).unwrap_or_default(), &sockets)).collect()
        }
        #[cfg(not(target_os = "linux"))]
        pub fn connections(&self) -> Vec<Connection> {
            crate::watchdog::circuits::network::from_lsof(&ask(Path::new("/usr/sbin/lsof"), &["-nP", "-a", "-p", &self.pid.to_string(), "-iTCP", "-Fn"]).unwrap_or_default())
        }
    }

    fn cores() -> usize { std::thread::available_parallelism().map_or(1, |n| n.get()) }

    /// Fewer processor cores for Fenvyr and for everything it starts.
    pub fn behave(percent: u32) -> bool {
        let n = (cores() * percent as usize / 100).max(1);
        // Other programs get the processor first. What we start inherits this.
        unsafe { libc::nice(10); }
        let done = keep_to(n);
        let _ = rayon::ThreadPoolBuilder::new().num_threads(n).build_global();
        for name in ["CARGO_BUILD_JOBS", "GOMAXPROCS", "OMP_NUM_THREADS", "LLAMA_ARG_THREADS"] { if std::env::var_os(name).is_none() { std::env::set_var(name, n.to_string()); } }
        done
    }

    #[cfg(target_os = "linux")]
    fn keep_to(n: usize) -> bool {
        unsafe {
            let size = std::mem::size_of::<libc::cpu_set_t>();
            let (mut old, mut new): (libc::cpu_set_t, libc::cpu_set_t) = (std::mem::zeroed(), std::mem::zeroed());
            if libc::sched_getaffinity(0, size, &mut old) != 0 { return false; }
            for c in (0..libc::CPU_SETSIZE as usize).filter(|c| libc::CPU_ISSET(*c, &old)).take(n) { libc::CPU_SET(c, &mut new); }
            libc::sched_setaffinity(0, size, &new) == 0
        }
    }
    /// macOS cannot tie a program to cores. It gets fewer threads, and breaks.
    #[cfg(not(target_os = "linux"))]
    fn keep_to(_: usize) -> bool { true }

    pub fn limit_processor(_: u32) -> bool { true }
    /// The limit of cores is set once, so programs also get breaks when others are busy.
    pub const LIMITS_PROCESSOR: bool = false;

    #[cfg(target_os = "linux")]
    pub fn times() -> Option<Times> {
        let t = std::fs::read_to_string("/proc/stat").ok()?;
        let n: Vec<u64> = t.lines().next()?.split_whitespace().skip(1).take(8).filter_map(|x| x.parse().ok()).collect();
        let total: u64 = n.iter().sum();
        Some(Times { busy: total - n.get(3)? - n.get(4)?, total, ours: 0 })
    }
    #[cfg(not(target_os = "linux"))]
    pub fn times() -> Option<Times> {
        extern "C" {
            fn mach_host_self() -> u32;
            fn host_statistics(host: u32, what: i32, out: *mut u32, count: *mut u32) -> i32;
        }
        const LOAD_OF_PROCESSOR: i32 = 3;
        static HOST: LazyLock<u32> = LazyLock::new(|| unsafe { mach_host_self() });
        // User, system, idle and nice, since the computer was started.
        let (mut t, mut n) = ([0u32; 4], 4);
        if unsafe { host_statistics(*HOST, LOAD_OF_PROCESSOR, t.as_mut_ptr(), &mut n) } != 0 { return None; }
        let total: u64 = t.iter().map(|x| *x as u64).sum();
        Some(Times { busy: total - t[2] as u64, total, ours: 0 })
    }

    pub fn disk_free_mb(p: &Path) -> Option<u64> {
        use std::os::unix::ffi::OsStrExt;
        let c = std::ffi::CString::new(p.as_os_str().as_bytes()).ok()?;
        let mut s: libc::statvfs = unsafe { std::mem::zeroed() };
        #[allow(clippy::unnecessary_cast)]
        (unsafe { libc::statvfs(c.as_ptr(), &mut s) } == 0).then(|| (s.f_bavail as u64).saturating_mul(s.f_frsize as u64) >> 20)
    }

    #[cfg(target_os = "linux")]
    fn number(p: PathBuf) -> Option<u32> { std::fs::read_to_string(p).ok()?.trim().parse().ok() }
    #[cfg(target_os = "linux")]
    fn inside(dir: &str) -> impl Iterator<Item = PathBuf> { std::fs::read_dir(dir).into_iter().flatten().flatten().map(|e| e.path()) }

    #[cfg(target_os = "linux")]
    pub fn memory_free() -> Option<u32> {
        let t = std::fs::read_to_string("/proc/meminfo").ok()?;
        let get = |k: &str| t.lines().find_map(|l| l.strip_prefix(k)?.split_whitespace().next()?.parse::<u64>().ok());
        Some((get("MemAvailable:")? * 100 / get("MemTotal:").filter(|t| *t > 0)?) as u32)
    }
    #[cfg(target_os = "linux")]
    pub fn battery() -> (bool, Option<u32>) {
        let b: Vec<PathBuf> = inside("/sys/class/power_supply").filter(|p| p.file_name().is_some_and(|n| n.to_string_lossy().starts_with("BAT"))).collect();
        let on = b.iter().any(|p| std::fs::read_to_string(p.join("status")).is_ok_and(|s| s.trim() == "Discharging"));
        (on, b.iter().filter_map(|p| number(p.join("capacity"))).max())
    }
    #[cfg(target_os = "linux")]
    pub fn processor_heat() -> Option<u32> {
        inside("/sys/class/thermal").filter(|p| std::fs::read_to_string(p.join("type")).is_ok_and(|t| t.contains("pkg_temp") || t.contains("cpu"))).filter_map(|p| number(p.join("temp"))).map(|t| t / 1000).max()
    }
    /// Cards of AMD and some others, as Linux shows them.
    #[cfg(target_os = "linux")]
    pub fn other_graphics() -> (Option<u32>, Option<u32>) {
        let cards: Vec<PathBuf> = inside("/sys/class/drm").map(|p| p.join("device")).collect();
        let heat = cards.iter().flat_map(|c| inside(&c.join("hwmon").to_string_lossy()).collect::<Vec<_>>()).filter_map(|h| number(h.join("temp1_input"))).map(|t| t / 1000).max();
        (cards.iter().filter_map(|c| number(c.join("gpu_busy_percent"))).max(), heat)
    }

    #[cfg(not(target_os = "linux"))]
    pub fn memory_free() -> Option<u32> { percent_after(&ask(Path::new("/usr/bin/memory_pressure"), &["-Q"])?, "free percentage:") }
    #[cfg(not(target_os = "linux"))]
    pub fn battery() -> (bool, Option<u32>) { super::mac_battery(&ask(Path::new("/usr/bin/pmset"), &["-g", "batt"]).unwrap_or_default()) }
    #[cfg(not(target_os = "linux"))]
    pub fn processor_heat() -> Option<u32> { None }
    #[cfg(not(target_os = "linux"))]
    pub fn other_graphics() -> (Option<u32>, Option<u32>) { (ask(Path::new("/usr/sbin/ioreg"), &["-r", "-d", "1", "-w", "0", "-c", "IOAccelerator"]).and_then(|t| percent_after(&t, "\"Device Utilization %\"=")), None) }
}

/// The number that follows `key`.
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
fn percent_after(text: &str, key: &str) -> Option<u32> {
    text.split_once(key)?.1.trim_start().chars().take_while(|c| c.is_ascii_digit()).collect::<String>().parse().ok()
}

#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
fn mac_battery(text: &str) -> (bool, Option<u32>) {
    let left = text.split_once('%').and_then(|(a, _)| a.rsplit(|c: char| !c.is_ascii_digit()).next()?.parse().ok());
    (text.contains("'Battery Power'"), left)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn graphics_answers_are_read() {
        assert_eq!(nvidia("7, 41\n93, 66\n"), (Some(93), Some(66)));
        assert_eq!(nvidia("[Unknown Error], 39\n"), (None, Some(39)));
        assert_eq!(nvidia("[N/A], [N/A]\n"), (None, None));
    }
    #[test] fn mac_answers_are_read() {
        assert_eq!(percent_after("{\"Device Utilization %\"=37,\"x\"=1}", "\"Device Utilization %\"="), Some(37));
        assert_eq!(percent_after("System-wide memory free percentage: 63%\n", "free percentage:"), Some(63));
        assert_eq!(mac_battery("Now drawing from 'Battery Power'\n -InternalBattery-0 (id=1)\t84%; discharging;"), (true, Some(84)));
        assert_eq!(mac_battery("Now drawing from 'AC Power'\n"), (false, None));
    }
    #[test] fn this_computer_can_be_read() {
        let mut m = Meter::new();
        let start = std::time::Instant::now();
        while start.elapsed() < std::time::Duration::from_millis(300) { std::hint::black_box(0); }
        let (all, ours) = m.read().expect("the load of the processor");
        assert!(all <= 100 && ours <= 100);
        let r = rest_of(&std::env::temp_dir().join("not/there"));
        assert!(r.memory_free.is_some_and(|m| m <= 100) && r.disk_free_mb.is_some(), "{r:?}");
    }
    #[test] fn open_connections_are_seen() {
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let me = Program::new(std::process::id(), false);
        let here = l.local_addr().unwrap().ip();
        assert!(me.connections().contains(&(here, None)));
        drop(l);
    }
}
