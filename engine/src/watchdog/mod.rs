//! The watchdog. It keeps Fenvyr from harming the computer it runs on, and the
//! privacy of the person who uses it.
//!
//! It is a set of fixed rules and not a language model: a model would need the
//! processor and the graphics card it has to protect, and could be talked out of a rule.
//!
//! - `circuits` judges one thing each: processor, graphics card, heat, memory, disk,
//!   battery, network and secrets.
//! - `logs` keeps what was done, in numbers, without your text.
//! - `limits` are yours to change within a safe range. There is no switch to turn it off.
//! - `computer` reads and slows down Windows, Linux and macOS.

pub mod circuits;
mod computer;
pub mod limits;
pub mod logs;

use crate::create::gallery;
use anyhow::{bail, Result};
use circuits::{battery, cpu, disk, gpu, heat, memory, network, secrets, Breaker, Reading, State};
use computer::{Meter, Program};
use limits::Limits;
use logs::Entry;
use serde_json::{json, Value};
use std::process::{Child, Command};
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering::Relaxed};
use std::sync::{Arc, LazyLock, Mutex, MutexGuard, OnceLock};
use std::thread::{sleep, Thread};
use std::time::{Duration, Instant};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    /// Compilers, tests, plugins and ffmpeg.
    Tool,
    /// The language model. It sees your questions and code.
    Model,
    /// The picture model. It sees your wishes and pictures.
    Draw,
}
impl Kind {
    fn name(self) -> &'static str { match self { Kind::Tool => "tool", Kind::Model => "model", Kind::Draw => "drawing" } }
    fn private(self) -> bool { self != Kind::Tool }
}

/// The highest values while a program worked, for the log.
#[derive(Default)]
struct Seen { since: Option<Instant>, users: u32, rested: Duration, cpu: Option<u32>, gpu: Option<u32>, heat: Option<u32>, gpu_sum: u64, gpu_count: u64 }

struct Watched { kind: Kind, program: Program, seen: Mutex<Seen>, rested_ms: AtomicU64, stopped: OnceLock<String> }
impl Watched {
    fn works(&self) -> bool { lock(&self.seen).users > 0 }
}

/// One program under watch. It is let go when this is dropped.
pub struct Guard { it: Arc<Watched>, _work: Option<Work> }
impl Guard {
    /// Why the watchdog ended this program, if it did.
    pub fn stopped(&self) -> Option<&str> { self.it.stopped.get().map(|s| s.as_str()) }
    /// Breaks do not count towards a time limit.
    pub fn rested(&self) -> Duration { Duration::from_millis(self.it.rested_ms.load(Relaxed)) }
    /// A model stays loaded between questions. It is only slowed while it works.
    pub fn work(&self) -> Work { Work::begin(&self.it) }
}
impl Drop for Guard { fn drop(&mut self) { lock(&DOG.watched).retain(|w| !Arc::ptr_eq(w, &self.it)); } }

pub struct Work(Arc<Watched>);
impl Work {
    fn begin(w: &Arc<Watched>) -> Work {
        { let mut s = lock(&w.seen); s.users += 1; if s.users == 1 { *s = Seen { users: 1, since: Some(Instant::now()), ..Seen::default() }; } }
        if let Some(t) = THREAD.get() { t.unpark(); }
        Work(w.clone())
    }
}
impl Drop for Work {
    fn drop(&mut self) {
        let mut s = lock(&self.0.seen);
        s.users -= 1;
        let took = s.since.map_or(Duration::ZERO, |t| t.elapsed());
        if s.users == 0 && took > Duration::from_secs(2) {
            logs::write(Entry::Done { work: self.0.kind.name(), seconds: took.as_secs(), cpu_top: s.cpu, gpu_top: s.gpu, gpu_average: s.gpu_sum.checked_div(s.gpu_count).map(|a| a as u32), heat_top: s.heat, rested_percent: (s.rested.as_secs_f32() / took.as_secs_f32() * 100.0) as u32 });
        }
    }
}

/// When the graphics card was read, its load and its temperature.
type Card = (Instant, Option<u32>, Option<u32>);

struct Dog { watched: Mutex<Vec<Arc<Watched>>>, limits: Mutex<Limits>, graphics: Mutex<Option<Card>>, working: AtomicBool, cap: AtomicU32, hidden: AtomicBool }
static DOG: LazyLock<Dog> = LazyLock::new(|| Dog { watched: Mutex::default(), limits: Mutex::new(Limits::load()), graphics: Mutex::default(), working: AtomicBool::new(false), cap: AtomicU32::new(0), hidden: AtomicBool::new(false) });
static THREAD: OnceLock<Thread> = OnceLock::new();

/// A bug elsewhere must not end the protection, so a poisoned lock is still used.
fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> { m.lock().unwrap_or_else(|e| e.into_inner()) }
fn limits() -> Limits { lock(&DOG.limits).clone() }

/// Limits this program, and begins to watch. Called once, before any work.
pub fn start() {
    let l = limits().battery(computer::battery().0);
    if !computer::behave(l.cpu) { logs::write(Entry::NoProcessorLimit); }
    DOG.cap.store(l.cpu, Relaxed);
    watch_from_now_on();
}

fn watch_from_now_on() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        let t = std::thread::spawn(watch);
        let _ = THREAD.set(t.thread().clone());
        std::thread::spawn(read_graphics);
    });
}

/// Puts a program under watch. `own_group` says that it may have started others.
pub fn guard(child: &Child, kind: Kind, own_group: bool) -> Guard {
    let it = Arc::new(Watched { kind, program: Program::new(child.id(), own_group), seen: Mutex::default(), rested_ms: AtomicU64::new(0), stopped: OnceLock::new() });
    lock(&DOG.watched).push(it.clone());
    let work = (kind != Kind::Model).then(|| Work::begin(&it));
    Guard { it, _work: work }
}

/// Hides passwords and keys from a program before it starts.
pub fn hide_secrets(cmd: &mut Command) {
    let n = secrets::hide(cmd, std::env::vars_os().filter_map(|(k, _)| k.into_string().ok()), &limits().keep_env);
    if n > 0 && !DOG.hidden.swap(true, Relaxed) { logs::write(Entry::SecretsHidden { count: n }); }
}

/// A question leaves this computer. It is written down every time, without its text.
pub fn sent(model: &'static str, bytes: usize, hidden: usize) { logs::write(Entry::Sent { model, bytes, hidden }); }

/// Before heavy work: refuses it when it would do harm, and waits while the computer is hot.
pub fn before(kind: Kind, cancel: &AtomicBool, progress: &dyn Fn(&str)) -> Result<()> {
    let start = Instant::now();
    let mut first_heat = None;
    loop {
        let mut r = computer::rest_of(&gallery());
        if kind != Kind::Tool { (r.gpu, r.gpu_heat) = computer::graphics(); }
        if let Some((circuit, value, why)) = refuse(kind, &r) {
            logs::write(Entry::Refused { work: kind.name(), circuit, value });
            bail!("the watchdog did not start this: {why}");
        }
        let l = limits();
        // Only a computer that is really hot has to wait. Then it waits until it is cool.
        let wait = if first_heat.is_none() { heat::over(&r, &l).is_some() } else { !heat::cool_enough(&r, &l) };
        if kind == Kind::Tool || !wait {
            if first_heat.is_some() { logs::write(Entry::Cooled { seconds: start.elapsed().as_secs(), heat: first_heat }); }
            return Ok(());
        }
        if first_heat.is_none() { first_heat = heat::hottest(&r); progress("letting the computer cool down first"); }
        if start.elapsed() > Duration::from_secs(300) {
            logs::write(Entry::Refused { work: kind.name(), circuit: heat::NAME, value: heat::hottest(&r) });
            bail!("the watchdog did not start this: the computer is still hot after 5 minutes. Close other programs, and check that air can reach the fan");
        }
        for _ in 0..10 { if cancel.load(Relaxed) { bail!("stopped"); } sleep(Duration::from_millis(200)); }
    }
}

fn refuse(kind: Kind, r: &Reading) -> Option<(&'static str, Option<u32>, &'static str)> {
    if kind != Kind::Model && disk::judge(r).0 == State::Open { return Some((disk::NAME, r.disk_free_mb.map(|m| m as u32), "less than 1 GB is free on the disk. Delete something first")); }
    if kind != Kind::Tool && memory::judge(r).0 == State::Open { return Some((memory::NAME, r.memory_free, "the memory is almost full. Close other programs and try again")); }
    if kind == Kind::Draw && battery::judge(r).0 == State::Open { return Some((battery::NAME, r.battery, "the battery is almost empty. Connect the charger and try again")); }
    None
}

/// Asks the graphics card on its own thread, because an answer takes a tenth of a second.
fn read_graphics() {
    loop {
        if DOG.working.load(Relaxed) {
            let (load, heat) = computer::graphics();
            *lock(&DOG.graphics) = Some((Instant::now(), load, heat));
        }
        sleep(Duration::from_millis(600));
    }
}

/// A program on a break. It goes on when this is dropped, whatever happens.
struct Paused<'a>(&'a Watched);
impl Drop for Paused<'_> { fn drop(&mut self) { self.0.program.resume(); } }

/// The card finishes what it was given before a break works, so very short breaks save nothing.
const CYCLE: Duration = Duration::from_millis(500);

fn watch() {
    let mut meter = Meter::new();
    let (mut hot, mut full, mut empty) = (Breaker::new(3), Breaker::new(4), Breaker::new(3));
    let (mut pace, mut cpu_pace) = (None::<gpu::Pace>, None::<gpu::Pace>);
    let (mut known, mut over) = (None, None);
    let (mut last, mut last_limits) = (Instant::now(), Instant::now());
    loop {
        let busy: Vec<Arc<Watched>> = lock(&DOG.watched).iter().filter(|w| w.works()).cloned().collect();
        let heavy = busy.iter().any(|w| w.kind.private());
        DOG.working.store(heavy, Relaxed);
        if !heavy { pace = None; known = None; over = None; }
        if busy.is_empty() { cpu_pace = None; std::thread::park_timeout(Duration::from_secs(1)); } else {
            let l = limits();
            let rest_gpu = if heavy { pace.get_or_insert_with(|| gpu::Pace::new(l.battery(false).gpu)).rest(over) } else { 0.0 };
            let rest_cpu = cpu_pace.as_ref().map_or(0.0, |p| p.rest(None));
            let breaks: Vec<(f32, &Watched)> = busy.iter().map(|w| (if w.kind.private() { rest_gpu.max(rest_cpu) } else { rest_cpu }, &**w)).collect();
            let rest = breaks.iter().map(|b| b.0).fold(0.0, f32::max);
            if rest > 0.02 {
                let now = Instant::now();
                let paused: Vec<Paused> = breaks.iter().filter(|b| b.0 > 0.02 && b.1.program.pause()).map(|b| Paused(b.1)).collect();
                sleep(CYCLE.mul_f32(rest));
                for p in &paused { lock(&p.0.seen).rested += now.elapsed(); p.0.rested_ms.fetch_add(now.elapsed().as_millis() as u64, Relaxed); }
            }
            sleep(CYCLE.mul_f32(1.0 - rest));
        }
        if last.elapsed() < Duration::from_millis(900) { continue; }
        last = Instant::now();

        // The limits may have been changed in another window.
        if last_limits.elapsed() > Duration::from_secs(5) { last_limits = last; *lock(&DOG.limits) = Limits::load(); }
        let (on_battery, _) = if busy.is_empty() { computer::battery() } else { (false, None) };
        let mut r = if busy.is_empty() { Reading { on_battery, ..Reading::default() } } else { computer::rest_of(&gallery()) };
        let l = limits().battery(r.on_battery);
        if let (true, Some((at, load, heat))) = (heavy, *lock(&DOG.graphics)) { if at.elapsed() < Duration::from_secs(5) {
            (r.gpu, r.gpu_heat) = (load, heat);
            if let (Some(load), Some(p), true) = (load, &mut pace, known != Some(at)) { p.measured(load, l.gpu); }
            known = Some(at);
        } }
        over = heat::over(&r, &l);
        if let Some((all, ours)) = meter.read() {
            r.cpu = Some(all);
            if computer::LIMITS_PROCESSOR {
                let share = cpu::share(l.cpu, all.saturating_sub(ours), over.is_some());
                if share.abs_diff(DOG.cap.load(Relaxed)) > 3 && computer::limit_processor(share) { DOG.cap.store(share, Relaxed); }
            } else if !busy.is_empty() {
                // Cores are limited already, so a break is only needed when measured.
                cpu_pace.get_or_insert_with(|| gpu::Pace::only_when_needed()).measured(all, l.cpu);
            }
        }
        for w in &busy { note(w, &r); }

        let too_hot = hot.open(heat::judge(&r, &l).0);
        let no_memory = full.open(memory::judge(&r).0);
        let no_battery = empty.open(battery::must_stop(&r));
        for w in &busy {
            let why = if w.kind.private() && network::leaves(&w.program.connections()) { Some((network::NAME, None, "the program tried to reach another computer. Nothing of yours may leave this one")) }
                else if too_hot { Some((heat::NAME, heat::hottest(&r), "the computer became too hot. Let it cool down, and check that air can reach the fan")) }
                else if no_memory { Some((memory::NAME, r.memory_free, "the memory was almost full. Close other programs and try again")) }
                else if no_battery && w.kind == Kind::Draw { Some((battery::NAME, r.battery, "the battery is almost empty. Connect the charger and try again")) }
                else { None };
            if let Some((circuit, value, why)) = why { stop(w, circuit, value, why); }
        }
    }
}

fn note(w: &Watched, r: &Reading) {
    let mut s = lock(&w.seen);
    s.cpu = s.cpu.max(r.cpu);
    s.gpu = s.gpu.max(r.gpu);
    s.heat = s.heat.max(heat::hottest(r));
    if let Some(g) = r.gpu { s.gpu_sum += g as u64; s.gpu_count += 1; }
}

fn stop(w: &Watched, circuit: &'static str, value: Option<u32>, why: &str) {
    if w.stopped.set(format!("the watchdog stopped this: {why}")).is_err() { return; }
    w.program.end();
    logs::write(Entry::Stopped { work: w.kind.name(), circuit, value });
}

/// `watchdog`, `watchdog cpu 60` and `watchdog reset`.
pub fn command(text: &str) -> Result<Value> {
    if !text.is_empty() {
        let new = limits().change(text)?;
        new.save()?;
        *lock(&DOG.limits) = new;
    }
    let l = limits();
    let mut meter = Meter::new();
    let (gpu, gpu_heat) = computer::graphics();
    sleep(Duration::from_millis(400));
    let r = Reading { cpu: meter.read().map(|c| c.0), gpu, gpu_heat, ..computer::rest_of(&gallery()) };
    let mut all = json!(circuits::all(&r, &l));
    let ok = |name, says| json!({ "name": name, "state": "ok", "says": says });
    all.as_array_mut().unwrap().extend([ok(network::NAME, if crate::cloud::account().is_some() { "models on this computer that contact another one are ended. The cloud is connected: what a cloud model is asked leaves this computer, and is listed in the log" } else { "models that contact another computer are ended" }), ok(secrets::NAME, "passwords and keys in your environment are hidden from programs")]);
    Ok(json!({ "limits": l, "now": r, "circuits": all, "recent": logs::recent(5), "log": logs::file() }))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn sleeper() -> Child { let mut c = if cfg!(windows) { let mut c = Command::new("ping"); c.args(["-n", "30", "127.0.0.1"]); c } else { let mut c = Command::new("sleep"); c.arg("30"); c }; c.stdout(std::process::Stdio::null()).spawn().unwrap() }

    #[test] fn harmful_work_is_not_started() {
        let r = Reading { memory_free: Some(2), disk_free_mb: Some(10), battery: Some(8), on_battery: true, ..Default::default() };
        assert_eq!(refuse(Kind::Model, &r).unwrap().0, "memory");
        assert_eq!(refuse(Kind::Draw, &r).unwrap().0, "disk");
        assert_eq!(refuse(Kind::Draw, &Reading { memory_free: Some(50), disk_free_mb: None, ..r }).unwrap().0, "battery");
        assert!(refuse(Kind::Model, &Reading { memory_free: Some(50), ..r }).is_none());
        for k in [Kind::Tool, Kind::Model, Kind::Draw] { assert!(refuse(k, &Reading::default()).is_none()); }
    }
    #[test] fn a_stopped_program_ends_and_says_why() {
        let mut c = sleeper();
        let g = guard(&c, Kind::Tool, false);
        assert!(g.stopped().is_none());
        // Without `logs::write`: a test must not add to the log of the person who runs it.
        g.it.stopped.set("why".into()).unwrap();
        g.it.program.end();
        assert!(!c.wait().unwrap().success());
        assert_eq!(g.stopped(), Some("why"));
    }
    #[test] fn a_break_always_ends() {
        let mut c = sleeper();
        let g = guard(&c, Kind::Tool, false);
        for _ in 0..5 { assert!(g.it.program.pause()); drop(Paused(&g.it)); }
        assert!(c.try_wait().unwrap().is_none());
        c.kill().unwrap();
        c.wait().unwrap();
    }
    #[test] fn a_program_is_let_go() {
        let mut c = sleeper();
        let g = guard(&c, Kind::Model, false);
        let it = g.it.clone();
        assert!(!it.works());
        { let _w = g.work(); assert!(it.works()); }
        assert!(!it.works());
        c.kill().unwrap();
        c.wait().unwrap();
        drop(g);
        assert!(!lock(&DOG.watched).iter().any(|w| Arc::ptr_eq(w, &it)));
    }
}
