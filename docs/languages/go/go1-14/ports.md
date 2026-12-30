# Introduction to Go 1.14: Ports

### Darwin

Go 1.14 is the last release that will run on macOS 10.11 El Capitan.
Go 1.15 will require macOS 10.12 Sierra or later.

Go 1.14 is the last Go release to support 32-bit binaries on
macOS (the `darwin/386` port). They are no longer
supported by macOS, starting with macOS 10.15 (Catalina).
Go continues to support the 64-bit `darwin/amd64` port.

Go 1.14 will likely be the last Go release to support 32-bit
binaries on iOS, iPadOS, watchOS, and tvOS
(the `darwin/arm` port). Go continues to support the
64-bit `darwin/arm64` port.

### Windows

Go binaries on Windows now
have [DEP
(Data Execution Prevention)](https://docs.microsoft.com/en-us/windows/win32/memory/data-execution-prevention) enabled.

On Windows, creating a file
via [`os.OpenFile`](/pkg/os#CreateFile) with
the [`os.O_CREATE`](/pkg/os/#O_CREATE) flag, or
via [`syscall.Open`](/pkg/syscall#Open) with
the [`syscall.O_CREAT`](/pkg/syscall#O_CREAT)
flag, will now create the file as read-only if the
bit `0o200` (owner write permission) is not set in the
permission argument. This makes the behavior on Windows more like
that on Unix systems.

### WebAssembly

JavaScript values referenced from Go via `js.Value`
objects can now be garbage collected.

`js.Value` values can no longer be compared using
the `==` operator, and instead must be compared using
their `Equal` method.

`js.Value` now
has `IsUndefined`, `IsNull`,
and `IsNaN` methods.

### RISC-V

Go 1.14 contains experimental support for 64-bit RISC-V on Linux
(`GOOS=linux`, `GOARCH=riscv64`). Be aware
that performance, assembly syntax stability, and possibly
correctness are a work in progress.

### FreeBSD

Go now supports the 64-bit ARM architecture on FreeBSD 12.0 or later (the
`freebsd/arm64` port).

### Native Client (NaCl)

As [announced](go1.13#ports) in the Go 1.13 release notes,
Go 1.14 drops support for the Native Client platform (`GOOS=nacl`).

### Illumos

The runtime now respects zone CPU caps
(the `zone.cpu-cap` resource control)
for `runtime.NumCPU` and the default value
of `GOMAXPROCS`.

---
Source: The Go project, https://go.dev/doc/go1.14. Licence: BSD 3-Clause, text CC BY 4.0.
