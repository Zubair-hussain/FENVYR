# Introduction to Go 1.18: Linker

The linker emits [far fewer relocations](https://tailscale.com/blog/go-linker/).
As a result, most codebases will link faster, require less memory to link,
and generate smaller binaries.
Tools that process Go binaries should use Go 1.18's `debug/gosym` package
to transparently handle both old and new binaries.

The new `-asan` linker option supports the
new `go` command `-asan` option.

---
Source: The Go project, https://go.dev/doc/go1.18. Licence: BSD 3-Clause, text CC BY 4.0.
