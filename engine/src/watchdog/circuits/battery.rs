//! The battery. Without the charger every limit is lower, and drawing stops early
//! enough that you can still save your work.

use super::{Reading, State};
use crate::watchdog::limits::ON_BATTERY;

pub const NAME: &str = "battery";
const NO_DRAWING: u32 = 20;
/// A drawing that already runs may go on until here.
const LEAST: u32 = 10;

pub fn judge(r: &Reading) -> (State, String) {
    if !r.on_battery { return (State::Ok, "on mains power".into()); }
    let Some(left) = r.battery else { return (State::Slow, format!("on battery, nothing goes above {ON_BATTERY}%")) };
    (if left < NO_DRAWING { State::Open } else { State::Slow }, format!("{left}% left without the charger, nothing goes above {ON_BATTERY}%, no drawing below {NO_DRAWING}%"))
}

pub fn must_stop(r: &Reading) -> State { if r.on_battery && r.battery.is_some_and(|b| b < LEAST) { State::Open } else { State::Ok } }

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn only_an_empty_battery_without_a_charger_stops_drawing() {
        let at = |on_battery, left| { let r = Reading { on_battery, battery: Some(left), ..Default::default() }; (judge(&r).0, must_stop(&r)) };
        assert_eq!(at(false, 5), (State::Ok, State::Ok));
        assert_eq!(at(true, 60), (State::Slow, State::Ok));
        assert_eq!(at(true, 15), (State::Open, State::Ok));
        assert_eq!(at(true, 9), (State::Open, State::Open));
    }
}
