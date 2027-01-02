# tie_to_us in engine/src/proc.rs

[Documentation](../README.md) · Source reference

## Signature

```
pub fn tie_to_us(child: &Child) -> Option<Job>
```

## Source

```
pub fn tie_to_us(child: &Child) -> Option<Job> {
    use std::os::windows::io::AsRawHandle;
    use windows_sys::Win32::System::JobObjects::*;
    unsafe {
        let h = CreateJobObjectW(std::ptr::null(), std::ptr::null());
        if h.is_null() { return None; }
        let job = Job(h);
        let mut info: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = std::mem::zeroed();
        info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
        let set = SetInformationJobObject(h, JobObjectExtendedLimitInformation, &info as *const _ as *const _, std::mem::size_of_val(&info) as u32);
        (set != 0 && AssignProcessToJobObject(h, child.as_raw_handle() as _) != 0).then_some(job)
    }
}
```

## Called from

- [engine/src/cloud.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/cloud.rs)
- [engine/src/create.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/create.rs)
- [engine/src/model.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/model.rs)
- [engine/src/proc.rs](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/proc.rs)

[engine/src/proc.rs, lines 126 to 138](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/proc.rs#L126-L138)

## See also

- [engine/src/proc.rs](../source/engine-proc.md)
