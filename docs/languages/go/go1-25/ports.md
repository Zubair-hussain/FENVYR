# Introduction to Go 1.25: Ports

### Darwin

As [announced](/doc/go1.24#darwin) in the Go 1.24 release notes, Go 1.25 requires macOS 12 Monterey or later.
Support for previous versions has been discontinued.

### Windows

Go 1.25 is the last release that contains the [broken](/doc/go1.24#windows) 32-bit windows/arm port (`GOOS=windows` `GOARCH=arm`). It will be removed in Go 1.26.

### AMD64

In `GOAMD64=v3` mode or higher, the compiler will now use fused
multiply-add instructions to make floating-point arithmetic faster and
more accurate. This may change the exact floating-point values that a
program generates.

To avoid fusing use an explicit `float64` cast, like `float64(a*b)+c`.

### Loong64

The linux/loong64 port now supports the race detector, gathering traceback information from C code
using [`runtime.SetCgoTraceback`](/pkg/runtime#SetCgoTraceback), and linking cgo programs with the
internal link mode.

### RISC-V

The linux/riscv64 port now supports the `plugin` build mode.

The `GORISCV64` environment variable now accepts a new value `rva23u64`,
which selects the RVA23U64 user-mode application profile.

[cross-site request forgery (csrf)]: https://developer.mozilla.org/en-US/docs/Web/Security/Attacks/CSRF
[sec-fetch-site]: https://developer.mozilla.org/en-US/docs/Web/HTTP/Headers/Sec-Fetch-Site

---
Source: The Go project, https://go.dev/doc/go1.25. Licence: BSD 3-Clause, text CC BY 4.0.
