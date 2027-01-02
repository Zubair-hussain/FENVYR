# NtSuspendProcess in engine/src/watchdog/computer.rs

[Documentation](../README.md) · Source reference

## Signature

```
fn NtSuspendProcess(process: HANDLE) -> i32;
```

## Source

```
        fn NtSuspendProcess(process: HANDLE) -> i32;
        fn NtResumeProcess(process: HANDLE) -> i32;
    }

    struct Owned(HANDLE);
    unsafe impl Send for Owned {}
    unsafe impl Sync for Owned {}
    impl Drop for Owned { fn drop(&mut self) { unsafe { CloseHandle(self.0); } } }

    /// A program of ours. The handle stays valid, so its number is never mistaken
    /// for a newer program's.
    pub struct Program { pid: u32, handle: Option<Owned> }
    impl Program {
        pub fn new(pid: u32, _group: bool) -> Program {
            let h = unsafe { OpenProcess(PROCESS_SUSPEND_RESUME | PROCESS_TERMINATE, 0, pid) };
            Program { pid, handle: (!h.is_null()).then_some(Owned(h)) }
        }
```

[engine/src/watchdog/computer.rs, lines 70 to 86](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/computer.rs#L70-L86)

## See also

- [engine/src/watchdog/computer.rs](../source/engine-watchdog-computer.md)
