# Debugging Go Code with GDB

The following instructions apply to the standard toolchain
(the `gc` Go compiler and tools).
Gccgo has native gdb support.

Note that
Delve is a better
alternative to GDB when debugging Go programs built with the standard
toolchain. It understands the Go runtime, data structures, and
expressions better than GDB. Delve currently supports Linux, OSX,
and Windows on `amd64`.
For the most up-to-date list of supported platforms, please see

 the Delve documentation.

GDB does not understand Go programs well.
The stack management, threading, and runtime contain aspects that differ
enough from the execution model GDB expects that they can confuse
the debugger and cause incorrect results even when the program is
compiled with gccgo.
As a consequence, although GDB can be useful in some situations (e.g.,
debugging Cgo code, or debugging the runtime itself), it is not
a reliable debugger for Go programs, particularly heavily concurrent
ones.  Moreover, it is not a priority for the Go project to address
these issues, which are difficult.

In short, the instructions below should be taken only as a guide to how
to use GDB when it works, not as a guarantee of success.

Besides this overview you might want to consult the
GDB manual.

---
Source: The Go project, https://go.dev/doc/gdb. Licence: BSD 3-Clause, text CC BY 4.0.
