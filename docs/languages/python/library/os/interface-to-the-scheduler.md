# os --- Miscellaneous operating system interfaces: Interface to the scheduler

These functions control how a process is allocated CPU time by the operating
system. They are only available on some Unix platforms. For more detailed
information, consult your Unix manpages.

New in version 3.3

The following scheduling policies are exposed if they are supported by the
operating system.

**`SCHED_OTHER`**

   The default scheduling policy.

**`SCHED_BATCH`**

   Scheduling policy for CPU-intensive processes that tries to preserve
   interactivity on the rest of the computer.

**`SCHED_DEADLINE`**

   Scheduling policy for tasks with deadline constraints.

   New in version 3.14

**`SCHED_IDLE`**

   Scheduling policy for extremely low priority background tasks.

**`SCHED_NORMAL`**

   Alias for `SCHED_OTHER`.

   New in version 3.14

**`SCHED_SPORADIC`**

   Scheduling policy for sporadic server programs.

**`SCHED_FIFO`**

   A First In First Out scheduling policy.

**`SCHED_RR`**

   A round-robin scheduling policy.

**`SCHED_RESET_ON_FORK`**

   This flag can be OR'ed with any other scheduling policy. When a process with
   this flag set forks, its child's scheduling policy and priority are reset to
   the default.

**`sched_param(sched_priority)`**

   This class represents tunable scheduling parameters used in
   `sched_setparam`, `sched_setscheduler`, and
   `sched_getparam`. It is immutable.

   At the moment, there is only one possible parameter:

   **`sched_priority`**

      The scheduling priority for a scheduling policy.

**`sched_get_priority_min(policy)`**

   Get the minimum priority value for *policy*. *policy* is one of the
   scheduling policy constants above.

**`sched_get_priority_max(policy)`**

   Get the maximum priority value for *policy*. *policy* is one of the
   scheduling policy constants above.

**`sched_setscheduler(pid, policy, param, /)`**

   Set the scheduling policy for the process with PID *pid*. A *pid* of 0 means
   the calling process. *policy* is one of the scheduling policy constants
   above. *param* is a `sched_param` instance.

**`sched_getscheduler(pid, /)`**

   Return the scheduling policy for the process with PID *pid*. A *pid* of 0
   means the calling process. The result is one of the scheduling policy
   constants above.

**`sched_setparam(pid, param, /)`**

   Set the scheduling parameters for the process with PID *pid*. A *pid* of 0 means
   the calling process. *param* is a `sched_param` instance.

**`sched_getparam(pid, /)`**

   Return the scheduling parameters as a `sched_param` instance for the
   process with PID *pid*. A *pid* of 0 means the calling process.

**`sched_rr_get_interval(pid, /)`**

   Return the round-robin quantum in seconds for the process with PID *pid*. A
   *pid* of 0 means the calling process.

**`sched_yield()`**

   Voluntarily relinquish the CPU. See `sched_yield(2)` for details.

**`sched_setaffinity(pid, mask, /)`**

   Restrict the process with PID *pid* (or the current process if zero) to a
   set of CPUs.  *mask* is an iterable of integers representing the set of
   CPUs to which the process should be restricted.

**`sched_getaffinity(pid, /)`**

   Return the set of CPUs the process with PID *pid* is restricted to.

   If *pid* is zero, return the set of CPUs the calling thread of the current
   process is restricted to.

   See also the `process_cpu_count` function.

---
Source: Python documentation, https://docs.python.org/3/library/os.html. Licence: PSF License 2, examples 0BSD.
