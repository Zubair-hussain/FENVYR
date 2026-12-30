# Introduction to Go 1.23: Linker

The linker now disallows using a `//go:linkname` directive to refer to
internal symbols in the standard library (including the runtime) that
are not marked with `//go:linkname` on their definitions.
Similarly, the linker disallows references to such symbols from assembly
code.
For backward compatibility, existing usages of `//go:linkname` found in
a large open-source code corpus remain supported.
Any new references to standard library internal symbols will be disallowed.

A linker command line flag `-checklinkname=0` can be used to disable
this check, for debugging and experimenting purposes.

When building a dynamically linked ELF binary (including PIE binary), the
new `-bindnow` flag enables immediate function binding.

---
Source: The Go project, https://go.dev/doc/go1.23. Licence: BSD 3-Clause, text CC BY 4.0.
