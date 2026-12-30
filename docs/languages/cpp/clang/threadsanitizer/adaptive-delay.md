# ThreadSanitizer: Adaptive Delay

### Overview

Adaptive Delay is an optional ThreadSanitizer feature that injects delays at
synchronization points to explore novel thread interleavings and increase the
likelihood of exposing data races. By perturbing thread scheduling, adaptive
delay creates more opportunities for concurrent accesses to shared data,
improving race detection.

Adaptive delay is particularly useful for:

- Detecting races in rarely-executed thread interleavings or code paths
- Testing parallel data structures and algorithms

When enabled, adaptive delay maintains a configurable time budget to balance
race exposure against performance overhead. The delays can be

> - random amount of spin cycles
> - a single yield to the OS scheduler
> - random usleep

The strategy prioritizes high-value synchronization points:

- Relaxed atomic operations receive cheap delays (spin cycles) with low sampling
- Synchronizing atomic operations (acquire/release/seq_cst) receive moderate
  delays with higher sampling
- Mutex and thread lifecycle operations receive the longest delays with highest
  sampling

The delays focus on synchronization points with clear happens-before relationships,
as those are most likely to expose data races.

### Enabling Adaptive Delay

Adaptive delay is disabled by default. Enable it by setting the
`enable_adaptive_delay` flag:

```console
$ TSAN_OPTIONS=enable_adaptive_delay=1 ./myapp
```

### Configuration Options

### Examples

Enable adaptive delay with moderate aggressiveness:

```console
$ TSAN_OPTIONS=enable_adaptive_delay=1:adaptive_delay_aggressiveness=50 ./myapp
```

Enable aggressive delay injection:

```console
$ TSAN_OPTIONS=enable_adaptive_delay=1:adaptive_delay_aggressiveness=200 ./myapp
```

Increase sampling frequency for mutex operations:

```console
$ TSAN_OPTIONS=enable_adaptive_delay=1:adaptive_delay_mutex_sample_rate=5 ./myapp
```

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/ThreadSanitizer.html. Licence: Apache-2.0 with LLVM exceptions.
