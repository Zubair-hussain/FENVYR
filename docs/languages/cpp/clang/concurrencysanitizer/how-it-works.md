# ConcurrencySanitizer: How it works

The instrumentation marks memory accesses with a runtime function. The runtime
then samples these accesses. Sampling is fundamentally stalling a given value
while checking if any other threads have touched it during that window. This is
done using a **watchpoint** table and by **value comparison**. Each probed
access sets up a tripwire and checks later if another thread triggered it like
in the following pseudocode:

```c
static u64 watchpoints[N]; // Hash-indexed, zero is empty.

// Emitted before the access to simulate a stalled operation.
void check_access(volatile void *addr, u32 size, u32 type) {
    // Every access probes. A read conflicts only with a watched write, a
    // write conflicts with either.
    if (u64 *wp = find_watchpoint(addr, size, type))
        consume(wp, this_pc()); // Hand our location to the owner.

    if (!should_sample()) // 1-in-N chance for a non-atomic access.
        return;

    u64 *wp = arm_watchpoint(addr, size, type);
    if (!wp) // Slot is already taken.
        return;

    auto old = read(addr, size);
    delay(ctx.rand()); // Randomized, bounded.
    auto new = read(addr, size);

    if (void *peer = disarm(wp))
        report_race(addr, this_pc(), peer);
    else if (new != old)
        report_race(addr, this_pc(), UNKNOWN);
}
```

The probability of detecting a race and the overhead of the sanitizer is
directly related to the probability of sampling and the length of the delay. The
watchpoint table can be omitted to make a minimal detector with less coverage.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/ConcurrencySanitizer.html. Licence: Apache-2.0 with LLVM exceptions.
