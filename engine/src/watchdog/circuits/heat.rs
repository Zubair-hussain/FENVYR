//! Heat. Above the limit everything slows down. Ten degrees more ends the work.

use super::{not_measured, Reading, State};
use crate::watchdog::limits::Limits;

pub const NAME: &str = "heat";
const TOO_HOT: u32 = 10;
/// Processors are built to run about this much hotter than graphics cards.
const PROCESSOR: u32 = 10;

/// How many degrees the hottest part is above its limit.
pub fn over(r: &Reading, l: &Limits) -> Option<u32> {
    [r.gpu_heat.map(|t| (t, l.heat)), r.cpu_heat.map(|t| (t, l.heat + PROCESSOR))].into_iter().flatten().filter_map(|(t, most)| t.checked_sub(most)).max()
}

/// The value to show and to log: the hottest part.
pub fn hottest(r: &Reading) -> Option<u32> { r.gpu_heat.max(r.cpu_heat) }

pub fn judge(r: &Reading, l: &Limits) -> (State, String) {
    let parts: Vec<String> = [("graphics card", r.gpu_heat), ("processor", r.cpu_heat)].iter().filter_map(|(n, t)| t.map(|t| format!("{n} {t} °C"))).collect();
    if parts.is_empty() { return not_measured("the temperature is not known here"); }
    let state = match over(r, l) { None => State::Ok, Some(d) if d < TOO_HOT => State::Slow, Some(_) => State::Open };
    (state, format!("{}, slower from {} °C, stopped at {} °C", parts.join(", "), l.heat, l.heat + TOO_HOT))
}

/// Work begins again only when the computer is clearly cooler than the limit.
pub fn cool_enough(r: &Reading, l: &Limits) -> bool { over(r, &Limits { heat: l.heat - 5, ..l.clone() }).is_none() }

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn warm_is_fine_hot_is_slow_and_too_hot_stops() {
        let l = Limits::default();
        let at = |gpu| judge(&Reading { gpu_heat: Some(gpu), ..Default::default() }, &l).0;
        assert_eq!([at(40), at(79), at(80), at(89), at(90), at(105)], [State::Ok, State::Ok, State::Slow, State::Slow, State::Open, State::Open]);
        assert_eq!(judge(&Reading { cpu_heat: Some(89), ..Default::default() }, &l).0, State::Ok);
        assert_eq!(judge(&Reading { cpu_heat: Some(100), gpu_heat: Some(50), ..Default::default() }, &l).0, State::Open);
    }
    #[test] fn it_cools_below_the_limit_before_work_begins() {
        let l = Limits::default();
        let at = |gpu| cool_enough(&Reading { gpu_heat: Some(gpu), ..Default::default() }, &l);
        assert!(at(74) && !at(76) && !at(85));
        assert!(cool_enough(&Reading::default(), &l));
    }
}
