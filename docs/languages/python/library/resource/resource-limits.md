# resource --- Resource usage information: Resource Limits

Resources usage can be limited using the `setrlimit` function described
below. Each resource is controlled by a pair of limits: a soft limit and a hard
limit. The soft limit is the current limit, and may be lowered or raised by a
process over time. The soft limit can never exceed the hard limit. The hard
limit can be lowered to any value greater than the soft limit, but not raised.
(Only processes with the effective UID of the super-user can raise a hard
limit.)

The specific resources that can be limited are system dependent. They are
described in the `getrlimit(2)` man page.  The resources listed below
are supported when the underlying operating system supports them; resources
which cannot be checked or controlled by the operating system are not defined in
this module for those platforms.

**`RLIM_INFINITY`**

   Constant used to represent the limit for an unlimited resource.

   Changed in version 3.15
      It is now always positive.
      Previously, it could be negative, such as -1 or -3.

**`RLIM_SAVED_CUR`**

**`RLIM_SAVED_MAX`**

   Constants used to represent the soft and hard limit values if they
   cannot be represented in the `rlim_t` value in C.
   Can be equal to `RLIM_INFINITY`.

   New in version 3.15

**`getrlimit(resource)`**

   Returns a tuple `(soft, hard)` with the current soft and hard limits of
   *resource*. Raises `ValueError` if an invalid resource is specified, or
   `error` if the underlying system call fails unexpectedly.

**`setrlimit(resource, limits)`**

   Sets new limits of consumption of *resource*. The *limits* argument must be a
   tuple `(soft, hard)` of two integers describing the new limits. A value of
   `resource.RLIM_INFINITY` can be used to request a limit that is
   unlimited.

   Raises `ValueError` if an invalid resource is specified, if the new soft
   limit exceeds the hard limit, or if a process tries to raise its hard limit.
   Specifying a limit of `resource.RLIM_INFINITY` when the hard or
   system limit for that resource is not unlimited will result in a
   `ValueError`.  A process with the effective UID of super-user can
   request any valid limit value, including unlimited, but `ValueError`
   will still be raised if the requested limit exceeds the system imposed
   limit.

   `setrlimit` may also raise `error` if the underlying system call
   fails.

   VxWorks only supports setting `RLIMIT_NOFILE`.

**`prlimit(pid, resource[, limits])`**

   Combines `setrlimit` and `getrlimit` in one function and
   supports to get and set the resources limits of an arbitrary process. If
   *pid* is 0, then the call applies to the current process. *resource* and
   *limits* have the same meaning as in `setrlimit`, except that
   *limits* is optional.

   When *limits* is not given the function returns the *resource* limit of the
   process *pid*. When *limits* is given the *resource* limit of the process is
   set and the former resource limit is returned.

   Raises `ProcessLookupError` when *pid* can't be found and
   `PermissionError` when the user doesn't have `CAP_SYS_RESOURCE` for
   the process.

   New in version 3.4

These symbols define resources whose consumption can be controlled using the
`setrlimit` and `getrlimit` functions described below. The values of
these symbols are exactly the constants used by C programs.

The Unix man page for `getrlimit(2)` lists the available resources.
Note that not all systems use the same symbol or same value to denote the same
resource.  This module does not attempt to mask platform differences --- symbols
not defined for a platform will not be available from this module on that
platform.

**`RLIMIT_CORE`**

   The maximum size (in bytes) of a core file that the current process can create.
   This may result in the creation of a partial core file if a larger core would be
   required to contain the entire process image.

**`RLIMIT_CPU`**

   The maximum amount of processor time (in seconds) that a process can use. If
   this limit is exceeded, a `signal.SIGXCPU` signal is sent to the process. (See
   the `signal` module documentation for information about how to catch this
   signal and do something useful, e.g. flush open files to disk.)

**`RLIMIT_FSIZE`**

   The maximum size of a file which the process may create.

**`RLIMIT_DATA`**

   The maximum size (in bytes) of the process's heap.

**`RLIMIT_STACK`**

   The maximum size (in bytes) of the call stack for the current process.  This only
   affects the stack of the main thread in a multi-threaded process.

**`RLIMIT_RSS`**

   The maximum resident set size that should be made available to the process.

**`RLIMIT_NPROC`**

   The maximum number of processes the current process may create.

**`RLIMIT_NOFILE`**

   The maximum number of open file descriptors for the current process.

**`RLIMIT_OFILE`**

   The BSD name for `RLIMIT_NOFILE`.

**`RLIMIT_MEMLOCK`**

   The maximum address space which may be locked in memory.

**`RLIMIT_VMEM`**

   The largest area of mapped memory which the process may occupy.
   Usually an alias of `RLIMIT_AS`.

**`RLIMIT_AS`**

   The maximum area (in bytes) of address space which may be taken by the process.

**`RLIMIT_MSGQUEUE`**

   The number of bytes that can be allocated for POSIX message queues.

   New in version 3.4

**`RLIMIT_NICE`**

   The ceiling for the process's nice level (calculated as 20 - rlim_cur).

   New in version 3.4

**`RLIMIT_RTPRIO`**

   The ceiling of the real-time priority.

   New in version 3.4

**`RLIMIT_RTTIME`**

   The time limit (in microseconds) on CPU time that a process can spend
   under real-time scheduling without making a blocking syscall.

   New in version 3.4

**`RLIMIT_SIGPENDING`**

   The number of signals which the process may queue.

   New in version 3.4

**`RLIMIT_SBSIZE`**

   The maximum size (in bytes) of socket buffer usage for this user.
   This limits the amount of network memory, and hence the amount of mbufs,
   that this user may hold at any time.

   New in version 3.4

**`RLIMIT_SWAP`**

   The maximum size (in bytes) of the swap space that may be reserved or
   used by all of this user id's processes.
   This limit is enforced only if bit 1 of the vm.overcommit sysctl is set.
   Please see
   [tuning(7)](https://man.freebsd.org/cgi/man.cgi?query=tuning&sektion=7)
   for a complete description of this sysctl.

   New in version 3.4

**`RLIMIT_NPTS`**

   The maximum number of pseudo-terminals created by this user id.

   New in version 3.4

**`RLIMIT_KQUEUES`**

   The maximum number of kqueues this user id is allowed to create.

   New in version 3.10

**`RLIMIT_NTHR`**

   The maximum number of threads for this user id, not counting the main
   and kernel threads.

   New in version 3.15

**`RLIMIT_PIPEBUF`**

   The maximum total size of in-kernel buffers for bi-directional pipes/fifos
   that this user id is allowed to consume.

   New in version 3.15

**`RLIMIT_THREADS`**

   The maximum number of threads each process can create.

   New in version 3.15

**`RLIMIT_UMTXP`**

   The limit of the number of process-shared Posix thread library objects
   allocated by user id.

   New in version 3.15

---
Source: Python documentation, https://docs.python.org/3/library/resource.html. Licence: PSF License 2, examples 0BSD.
