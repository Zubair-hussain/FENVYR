//! Memory. When it runs out, the whole computer freezes, so the work ends before.

use super::{not_measured, Reading, State};

pub const NAME: &str = "memory";
const LEAST: u32 = 4;

pub fn judge(r: &Reading) -> (State, String) {
    let Some(free) = r.memory_free else { return not_measured("the free memory is not known here") };
    (if free < LEAST { State::Open } else { State::Ok }, format!("{free}% free, stopped below {LEAST}%"))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn nearly_no_memory_opens_it() {
        let at = |m| judge(&Reading { memory_free: Some(m), ..Default::default() }).0;
        assert_eq!([at(3), at(4), at(60)], [State::Open, State::Ok, State::Ok]);
    }
}
