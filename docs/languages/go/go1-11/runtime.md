# Introduction to Go 1.11: Runtime

The runtime now uses a sparse heap layout so there is no longer a
limit to the size of the Go heap (previously, the limit was 512GiB).
This also fixes rare "address space conflict" failures in mixed Go/C
binaries or binaries compiled with `-race`.

On macOS and iOS, the runtime now uses `libSystem.dylib` instead of
calling the kernel directly. This should make Go binaries more
compatible with future versions of macOS and iOS.
The [syscall](/pkg/syscall) package still makes direct
system calls; fixing this is planned for a future release.

---
Source: The Go project, https://go.dev/doc/go1.11. Licence: BSD 3-Clause, text CC BY 4.0.
