# Introduction to Go 1.7: Changes to the language

There is one tiny language change in this release.
The section on [terminating statements](/ref/spec#Terminating_statements)
clarifies that to determine whether a statement list ends in a terminating statement,
the “final non-empty statement” is considered the end,
matching the existing behavior of the gc and gccgo compiler toolchains.
In earlier releases the definition referred only to the “final statement,”
leaving the effect of trailing empty statements at the least unclear.
The [`go/types`](/pkg/go/types/)
package has been updated to match the gc and gccgo compiler toolchains
in this respect.
This change has no effect on the correctness of existing programs.

---
Source: The Go project, https://go.dev/doc/go1.7. Licence: BSD 3-Clause, text CC BY 4.0.
