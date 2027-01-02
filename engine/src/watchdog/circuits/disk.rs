//! The disk with your pictures and videos. A full one stops other programs too.

use super::{not_measured, Reading, State};

pub const NAME: &str = "disk";
const LEAST_MB: u64 = 1024;

pub fn judge(r: &Reading) -> (State, String) {
    let Some(free) = r.disk_free_mb else { return not_measured("the free space is not known here") };
    (if free < LEAST_MB { State::Open } else { State::Ok }, format!("{:.1} GB free, pictures and videos need 1 GB", free as f64 / 1024.0))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn a_nearly_full_disk_opens_it() {
        let at = |m| judge(&Reading { disk_free_mb: Some(m), ..Default::default() }).0;
        assert_eq!([at(200), at(1024)], [State::Open, State::Ok]);
    }
}
