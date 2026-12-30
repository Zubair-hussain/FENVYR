# Introduction: Operating systems

It is impossible to guarantee long-term compatibility with operating
system interfaces, which are changed by outside parties.
The `syscall` package
is therefore outside the purview of the guarantees made here.
As of Go version 1.4, the `syscall` package is frozen.
Any evolution of the system call interface must be supported elsewhere,
such as in the
go.sys subrepository.
For details and background, see
this document.

---
Source: The Go project, https://go.dev/doc/go1compat. Licence: BSD 3-Clause, text CC BY 4.0.
