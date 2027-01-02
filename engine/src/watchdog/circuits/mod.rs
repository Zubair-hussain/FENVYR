//! The circuit breakers. Each one looks at one thing and says what to do about it.
//! They only judge: reading the computer and acting on the answer happen outside,
//! so every rule can be tested without heating up a real computer.

pub mod battery;
pub mod cpu;
pub mod disk;
pub mod gpu;
pub mod heat;
pub mod memory;
pub mod network;
pub mod secrets;

use super::limits::Limits;
use serde::Serialize;

/// What was measured. `None` means that this computer does not tell.
#[derive(Serialize, Clone, Copy, Default, Debug, PartialEq)]
pub struct Reading {
    /// Percent of the whole processor, by all programs together.
    pub cpu: Option<u32>,
    pub gpu: Option<u32>,
    pub gpu_heat: Option<u32>,
    pub cpu_heat: Option<u32>,
    /// Percent of the memory that is free.
    pub memory_free: Option<u32>,
    pub disk_free_mb: Option<u64>,
    pub battery: Option<u32>,
    pub on_battery: bool,
}

#[derive(Serialize, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "snake_case")]
pub enum State { Ok, Slow, Open, NotMeasured }

#[derive(Serialize, Clone, PartialEq, Debug)]
pub struct Circuit { pub name: &'static str, pub state: State, pub says: String }

/// Opens after several bad readings in a row, so that one short peak stops nothing.
pub struct Breaker { needs: u32, bad: u32 }
impl Breaker {
    pub fn new(needs: u32) -> Breaker { Breaker { needs, bad: 0 } }
    pub fn open(&mut self, state: State) -> bool {
        self.bad = if state == State::Open { self.bad + 1 } else { 0 };
        self.bad >= self.needs
    }
}

/// Every circuit that depends on a measurement, for `fenvyr watchdog`.
pub fn all(r: &Reading, l: &Limits) -> Vec<Circuit> {
    let c = |name, (state, says): (State, String)| Circuit { name, state, says };
    vec![c(cpu::NAME, cpu::judge(r, l)), c(gpu::NAME, gpu::judge(r, l)), c(heat::NAME, heat::judge(r, l)), c(memory::NAME, memory::judge(r)), c(disk::NAME, disk::judge(r)), c(battery::NAME, battery::judge(r))]
}

fn not_measured(why: &str) -> (State, String) { (State::NotMeasured, why.into()) }

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn one_peak_does_not_open_a_breaker() {
        let mut b = Breaker::new(3);
        for s in [State::Open, State::Open, State::Ok, State::Open, State::Open] { assert!(!b.open(s)); }
        assert!(b.open(State::Open));
    }
    #[test] fn a_computer_that_tells_nothing_is_reported_honestly() {
        let all = all(&Reading::default(), &Limits::default());
        assert_eq!(all.len(), 6);
        assert!(all.iter().filter(|c| c.name != "battery").all(|c| c.state == State::NotMeasured), "{all:?}");
    }
}
