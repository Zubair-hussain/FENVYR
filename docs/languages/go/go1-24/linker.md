# Introduction to Go 1.24: Linker

The linker now generates a GNU build ID (the ELF `NT_GNU_BUILD_ID` note) on ELF platforms
and a UUID (the Mach-O `LC_UUID` load command) on macOS by default.
The build ID or UUID is derived from the Go build ID.
It can be disabled by the `-B none` linker flag, or overridden by the `-B 0xNNNN` linker
flag with a user-specified hexadecimal value.

---
Source: The Go project, https://go.dev/doc/go1.24. Licence: BSD 3-Clause, text CC BY 4.0.
