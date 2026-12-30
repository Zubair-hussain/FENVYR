# Setting up and using gccgo: Debugging

If you use the `-g` option when you compile, you can run
`gdb` on your executable. The debugger has only limited
knowledge about Go. You can set breakpoints, single-step,
etc. You can print variables, but they will be printed as though they
had C/C++ types. For numeric types this doesn't matter. Go strings
and interfaces will show up as two-element structures. Go
maps and channels are always represented as C pointers to run-time
structures.

---
Source: The Go project, https://go.dev/doc/install/gccgo. Licence: BSD 3-Clause, text CC BY 4.0.
