# table in engine/src/watchdog/computer.rs

[Documentation](../README.md) · Source reference

All TCP connections of one kind: 2 is IPv4 and 23 is IPv6.

## Signature

```
fn table<Row: Copy>(family: u32) -> Vec<Row>
```

## Source

```
    fn table<Row: Copy>(family: u32) -> Vec<Row> {
        let mut size = 0u32;
        unsafe { GetExtendedTcpTable(std::ptr::null_mut(), &mut size, 0, family, TCP_TABLE_OWNER_PID_ALL, 0) };
        // New connections can appear between the two calls.
        size += 4096;
        let mut b = vec![0u32; size as usize / 4 + 1];
        if unsafe { GetExtendedTcpTable(b.as_mut_ptr().cast(), &mut size, 0, family, TCP_TABLE_OWNER_PID_ALL, 0) } != 0 { return vec![]; }
        // The rows follow the number of rows, and both kinds hold only whole u32.
        let fits = (b.len() - 1) * 4 / std::mem::size_of::<Row>();
        (0..(b[0] as usize).min(fits)).map(|i| unsafe { b.as_ptr().add(1).cast::<Row>().add(i).read_unaligned() }).collect()
    }
```

[engine/src/watchdog/computer.rs, lines 103 to 113](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/watchdog/computer.rs#L103-L113)

## See also

- [engine/src/watchdog/computer.rs](../source/engine-watchdog-computer.md)
