# Introduction to Go 1.15: Linker

This release includes substantial improvements to the Go linker,
which reduce linker resource usage (both time and memory) and
improve code robustness/maintainability.

For a representative set of large Go programs, linking is 20% faster
and requires 30% less memory on average, for `ELF`-based
OSes (Linux, FreeBSD, NetBSD, OpenBSD, Dragonfly, and Solaris)
running on `amd64` architectures, with more modest
improvements for other architecture/OS combinations.

The key contributors to better linker performance are a newly
redesigned object file format, and a revamping of internal
phases to increase concurrency (for example, applying relocations to
symbols in parallel). Object files in Go 1.15 are slightly larger
than their 1.14 equivalents.

These changes are part of a multi-release project
to [modernize the Go
linker](/s/better-linker), meaning that there will be additional linker
improvements expected in future releases.

The linker now defaults to internal linking mode
for `-buildmode=pie` on
`linux/amd64` and `linux/arm64`, so these
configurations no longer require a C linker. External linking
mode (which was the default in Go 1.14 for
`-buildmode=pie`) can still be requested with
`-ldflags=-linkmode=external` flag.

---
Source: The Go project, https://go.dev/doc/go1.15. Licence: BSD 3-Clause, text CC BY 4.0.
