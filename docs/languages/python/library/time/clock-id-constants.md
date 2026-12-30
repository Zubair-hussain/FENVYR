# time --- Time access and conversions: Clock ID Constants

These constants are used as parameters for `clock_getres` and
`clock_gettime`.

**`CLOCK_BOOTTIME`**

   Identical to `CLOCK_MONOTONIC`, except it also includes any time that
   the system is suspended.

   This allows applications to get a suspend-aware monotonic  clock  without
   having to deal with the complications of `CLOCK_REALTIME`, which may
   have  discontinuities if the time is changed using `settimeofday()` or
   similar.

   New in version 3.7

**`CLOCK_HIGHRES`**

   The Solaris OS has a `CLOCK_HIGHRES` timer that attempts to use an optimal
   hardware source, and may give close to nanosecond resolution.
   `CLOCK_HIGHRES` is the nonadjustable, high-resolution clock.

   New in version 3.3

**`CLOCK_MONOTONIC`**

   Clock that cannot be set and represents monotonic time since some unspecified
   starting point.

   New in version 3.3

**`CLOCK_MONOTONIC_RAW`**

   Similar to `CLOCK_MONOTONIC`, but provides access to a raw
   hardware-based time that is not subject to NTP adjustments.

   New in version 3.3

**`CLOCK_MONOTONIC_RAW_APPROX`**

   Similar to `CLOCK_MONOTONIC_RAW`, but reads a value cached by
   the system at context switch and hence has less accuracy.

   New in version 3.13

**`CLOCK_PROCESS_CPUTIME_ID`**

   High-resolution per-process timer from the CPU.

   New in version 3.3

**`CLOCK_PROF`**

   High-resolution per-process timer from the CPU.

   New in version 3.7

**`CLOCK_TAI`**

   [International Atomic Time](https://www.nist.gov/pml/time-and-frequency-division/how-utcnist-related-coordinated-universal-time-utc-international)

   The system must have a current leap second table in order for this to give
   the correct answer.  PTP or NTP software can maintain a leap second table.

   New in version 3.9

**`CLOCK_THREAD_CPUTIME_ID`**

   Thread-specific CPU-time clock.

   New in version 3.3

**`CLOCK_UPTIME`**

   Time whose absolute value is the time the system has been running and not
   suspended, providing accurate uptime measurement, both absolute and
   interval.

   New in version 3.7

**`CLOCK_UPTIME_RAW`**

   Clock that increments monotonically, tracking the time since an arbitrary
   point, unaffected by frequency or time adjustments and not incremented while
   the system is asleep.

   New in version 3.8

**`CLOCK_UPTIME_RAW_APPROX`**

   Like `CLOCK_UPTIME_RAW`, but the value is cached by the system
   at context switches and therefore has less accuracy.

   New in version 3.13

The following constant is the only parameter that can be sent to
`clock_settime`.

**`CLOCK_REALTIME`**

   Real-time clock.  Setting this clock requires appropriate privileges.
   The clock is the same for all processes.

   New in version 3.3

---
Source: Python documentation, https://docs.python.org/3/library/time.html. Licence: PSF License 2, examples 0BSD.
