# limit_processor in engine/src/watchdog/computer.rs

[Documentation](../README.md) · Source reference

## Signature

```
pub fn limit_processor(percent: u32) -> bool
```

## Source

```
    pub fn limit_processor(percent: u32) -> bool {
        let Some(Some(job)) = JOB.get() else { return false };
        let info = JOBOBJECT_CPU_RATE_CONTROL_INFORMATION { ControlFlags: JOB_OBJECT_CPU_RATE_CONTROL_ENABLE | JOB_OBJECT_CPU_RATE_CONTROL_HARD_CAP, Anonymous: JOBOBJECT_CPU_RATE_CONTROL_INFORMATION_0 { CpuRate: percent.clamp(1, 100) * 100 } };
        unsafe { SetInformationJobObject(job.0, JobObjectCpuRateControlInformation, &info as *const _ as *const _, std::mem::size_of_val(&info) as u32) != 0 }
    }
```

## Called from

- [engine/src/watchdog/computer.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/computer.rs)
- [engine/src/watchdog/mod.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/mod.rs)

[engine/src/watchdog/computer.rs, lines 130 to 134](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/computer.rs#L130-L134)

## See also

- [engine/src/watchdog/computer.rs](../source/engine-watchdog-computer.md)
