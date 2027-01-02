//! The processor. A busy one is slowed down and never a reason to end the work.

use super::{not_measured, Reading, State};
use crate::watchdog::limits::Limits;

pub const NAME: &str = "processor";
/// Work goes on slowly even when other programs use everything.
const LEAST: u32 = 20;

pub fn judge(r: &Reading, l: &Limits) -> (State, String) {
    let most = l.battery(r.on_battery).cpu;
    let Some(now) = r.cpu else { return not_measured("the load is not known here") };
    (if now > most { State::Slow } else { State::Ok }, format!("{now}% in use, Fenvyr stays below {most}%"))
}

/// The share Fenvyr and its programs may use now: what the others leave below the limit.
pub fn share(limit: u32, others: u32, hot: bool) -> u32 {
    let limit = if hot { limit / 2 } else { limit };
    limit.saturating_sub(others).clamp(LEAST.min(limit), limit)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn others_come_first() {
        assert_eq!(share(80, 0, false), 80);
        assert_eq!(share(80, 50, false), 30);
        assert_eq!(share(80, 95, false), 20);
        assert_eq!(share(80, 0, true), 40);
        assert_eq!(share(20, 0, true), 10);
    }
}
