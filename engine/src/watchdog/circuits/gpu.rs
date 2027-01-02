//! The graphics card. No system lets a program ask for "at most 80%" of it, so the
//! model gets short breaks. Without a measurement the breaks have a fixed length.

use super::{not_measured, Reading, State};
use crate::watchdog::limits::Limits;

pub const NAME: &str = "graphics card";
/// The longest break, as a part of the time. A tenth always stays for the work.
const LONGEST: f32 = 0.9;
/// Below this load the card is not working for a model.
const QUIET: f32 = 30.0;

pub fn judge(r: &Reading, l: &Limits) -> (State, String) {
    let most = l.battery(r.on_battery).gpu;
    let Some(now) = r.gpu else { return not_measured("the load is not known here, so models get a break of a fixed length") };
    (if now > most { State::Slow } else { State::Ok }, format!("{now}% in use, models stay near {most}% on average"))
}

/// How much of the time a program rests. It follows what the computer really does.
pub struct Pace { rest: f32, load: Option<f32>, usual: bool }
impl Pace {
    /// For the graphics card. A model that writes uses all of it, so the usual break
    /// comes at once: a card at full speed for the allowed time is at its limit.
    pub fn new(limit: u32) -> Pace { Pace { rest: 1.0 - limit as f32 / 100.0, load: None, usual: true } }
    /// For a processor whose cores are limited already: no break until one is needed.
    pub fn only_when_needed() -> Pace { Pace { rest: 0.0, load: None, usual: false } }

    /// One new measurement. Single ones jump between nothing and everything, because
    /// they fall into a break or not. So their running average counts, and the steps
    /// are small and as large up as down: anything else turns the jumps into breaks.
    pub fn measured(&mut self, now: u32, limit: u32) {
        let load = self.load.map_or(now as f32, |l| l * 0.8 + now as f32 * 0.2);
        self.load = Some(load);
        // While a model loads, the card is quiet and breaks would only waste time.
        let least = if self.usual && load > QUIET { 1.0 - limit as f32 / 100.0 } else { 0.0 };
        // A little below the limit, so that the average ends up under it.
        let over = (load - (limit as f32 - 5.0)) / 100.0;
        self.rest = (self.rest + over * 0.1).clamp(least, LONGEST);
    }

    /// Above the heat limit half of the time is a break, and more with every degree.
    pub fn rest(&self, degrees_over: Option<u32>) -> f32 {
        degrees_over.map_or(self.rest, |d| self.rest.max(0.5 + d as f32 * 0.08)).min(LONGEST)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A card that is busy whenever the model is not resting.
    #[test] fn a_busy_card_settles_below_the_limit() {
        for limit in [20, 50, 80, 90] {
            let mut p = Pace::new(limit);
            let mut last = vec![];
            for _ in 0..200 { let load = (100.0 * (1.0 - p.rest(None))) as u32; p.measured(load, limit); last.push(load); }
            assert!(last[100..].iter().all(|l| *l <= limit && *l + 12 >= limit), "limit {limit}: {:?}", &last[100..]);
        }
    }
    /// One reading sees the card either at work or on a break.
    #[test] fn jumping_readings_do_not_stretch_the_breaks() {
        for limit in [50, 80] {
            let (mut p, mut seed, mut sum) = (Pace::new(limit), 7u64, 0.0);
            for _ in 0..3000 {
                seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
                let works = 1.0 - p.rest(None);
                sum += works;
                p.measured(if (seed >> 33) as f32 / (1u64 << 31) as f32 <= works { 92 } else { 5 }, limit);
            }
            let average = (sum / 30.0) as u32;
            assert!(average <= limit && average + 12 >= limit, "limit {limit}: {average}");
        }
    }
    #[test] fn a_card_with_time_to_spare_is_not_slowed() {
        let mut p = Pace::new(80);
        for _ in 0..50 { p.measured(10, 80); }
        assert_eq!(p.rest(None), 0.0);
    }
    #[test] fn a_limited_processor_gets_breaks_only_above_the_limit() {
        let mut p = Pace::only_when_needed();
        for _ in 0..50 { p.measured(70, 80); }
        assert_eq!(p.rest(None), 0.0);
        for _ in 0..50 { p.measured(100, 80); }
        assert!(p.rest(None) > 0.3);
    }
    #[test] fn the_work_never_stops_completely() {
        let mut p = Pace::new(50);
        for _ in 0..500 { p.measured(100, 50); }
        assert!(p.rest(Some(30)) <= 0.9);
    }
    #[test] fn heat_makes_longer_breaks() {
        let p = Pace::new(80);
        assert!(p.rest(Some(0)) >= 0.5 && p.rest(Some(4)) > p.rest(Some(0)));
    }
}
