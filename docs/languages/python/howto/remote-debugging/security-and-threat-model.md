# Remote debugging attachment protocol: Security and threat model

The remote debugging protocol relies on the same operating system primitives
used by native debuggers such as GDB and LLDB.  Attaching to a process
requires the **same privileges** that those debuggers require, for example
`ptrace` / Yama LSM on Linux, `task_for_pid` on macOS, and
`SeDebugPrivilege` on Windows.  Python does not introduce any new privilege
escalation path; if an attacker already possesses the permissions needed to
attach to a process, they could equally use GDB to read memory or inject
code.

The following principles define what is, and is not, considered a security
vulnerability in this feature:

Attaching requires OS-level privileges
   On every supported platform the operating system gates cross-process
   memory access behind privilege checks (`CAP_SYS_PTRACE`, root, or
   administrator rights).  A report that demonstrates an issue only after
   these privileges have already been obtained is **not** a vulnerability in
   CPython, since the OS security boundary was already crossed.

Crashes or memory errors when reading a compromised process are not vulnerabilities
   A tool that reads internal interpreter state from a target process must
   trust that memory to be well-formed.  If the target process has been
   corrupted or is controlled by an attacker, the debugger or profiler may
   crash, produce garbage output, or behave unpredictably.  This is the same
   risk accepted by every `ptrace`-based debugger.  Bugs in this category
   (buffer overflows, segmentation faults, or undefined behaviour triggered
   by reading corrupted state) are **not** treated as security issues, though
   fixes that improve robustness are welcome.

Vulnerabilities in the target process are not in scope
   If the Python process being debugged has already been compromised, the
   attacker already controls execution in that process.  Demonstrating further
   impact from that starting point does not constitute a vulnerability in the
   remote debugging protocol.

---
Source: Python documentation, https://docs.python.org/3/howto/remote_debugging.html. Licence: PSF License 2, examples 0BSD.
