//! How far Fenvyr may go on this computer: `~/.fenvyr/watchdog.json`.

use crate::proc::app_dir;
use anyhow::{bail, Context, Result};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// Percent of the whole processor, percent of the graphics card, and degrees Celsius.
#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
#[serde(default)]
pub struct Limits {
    pub cpu: u32,
    pub gpu: u32,
    pub heat: u32,
    /// Names of settings that programs may see although they look like secrets.
    pub keep_env: Vec<String>,
}
impl Default for Limits { fn default() -> Self { Limits { cpu: 80, gpu: 80, heat: 80, keep_env: vec![] } } }

/// On battery nothing goes above this.
pub const ON_BATTERY: u32 = 50;
const LOAD: std::ops::RangeInclusive<u32> = 20..=90;
const HEAT: std::ops::RangeInclusive<u32> = 60..=85;

pub fn file() -> PathBuf { app_dir().join("watchdog.json") }

impl Limits {
    /// A limit that is missing, damaged or unsafe never switches the watchdog off.
    pub fn read(text: &str) -> Limits { serde_json::from_str::<Limits>(text).unwrap_or_default().safe() }

    pub fn load() -> Limits { Limits::read(&std::fs::read_to_string(file()).unwrap_or_default()) }

    fn safe(mut self) -> Limits {
        self.cpu = self.cpu.clamp(*LOAD.start(), *LOAD.end());
        self.gpu = self.gpu.clamp(*LOAD.start(), *LOAD.end());
        self.heat = self.heat.clamp(*HEAT.start(), *HEAT.end());
        self
    }

    pub fn battery(&self, on_battery: bool) -> Limits {
        let most = if on_battery { ON_BATTERY } else { 100 };
        Limits { cpu: self.cpu.min(most), gpu: self.gpu.min(most), ..self.clone() }
    }

    /// `cpu 60`, `gpu 70`, `heat 75` or `reset`.
    pub fn change(&self, text: &str) -> Result<Limits> {
        const USE: &str = "use: watchdog, watchdog cpu N, watchdog gpu N, watchdog heat N or watchdog reset";
        if text == "reset" { return Ok(Limits { keep_env: self.keep_env.clone(), ..Limits::default() }); }
        let (what, n) = text.split_once(' ').context(USE)?;
        let n: u32 = n.trim().trim_end_matches(['%', 'C', 'c', '°']).trim().parse().ok().context(USE)?;
        let mut new = self.clone();
        let (place, range) = match what { "cpu" => (&mut new.cpu, LOAD), "gpu" => (&mut new.gpu, LOAD), "heat" => (&mut new.heat, HEAT), _ => bail!(USE) };
        if !range.contains(&n) { bail!("{what} can be {} to {}, so that the computer stays safe", range.start(), range.end()); }
        *place = n;
        Ok(new)
    }

    pub fn save(&self) -> Result<()> {
        std::fs::create_dir_all(app_dir())?;
        std::fs::write(file(), serde_json::to_string_pretty(self)?).context("the limits could not be saved")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn no_file_can_switch_the_limits_off() {
        assert_eq!(Limits::read(""), Limits::default());
        assert_eq!(Limits::read("{ damaged"), Limits::default());
        let l = Limits::read(r#"{"cpu":100,"gpu":1000,"heat":200}"#);
        assert_eq!((l.cpu, l.gpu, l.heat), (90, 90, 85));
        assert_eq!(Limits::read(r#"{"cpu":0}"#).cpu, 20);
    }
    #[test] fn limits_change_only_within_the_safe_range() {
        let l = Limits::default();
        assert_eq!(l.change("cpu 60").unwrap().cpu, 60);
        assert_eq!(l.change("gpu 55%").unwrap().gpu, 55);
        assert_eq!(l.change("cpu 60").unwrap().change("reset").unwrap(), l);
        for bad in ["cpu 100", "gpu 0", "heat 95", "fan 20", "cpu", "cpu lots", "off"] { assert!(l.change(bad).is_err(), "{bad}"); }
    }
    #[test] fn battery_lowers_but_never_raises() {
        let l = Limits { cpu: 30, ..Limits::default() };
        assert_eq!((l.battery(true).cpu, l.battery(true).gpu), (30, 50));
        assert_eq!(l.battery(false), l);
    }
}
