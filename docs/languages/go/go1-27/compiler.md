# Introduction to Go 1.27: Compiler

The compiler now resolves a relative filename in a `//line` or `/*line*/`
directive against the directory of the file containing the directive,
matching the behavior of [`go/scanner`](/pkg/go/scanner).
Absolute filenames are unaffected.
See [#70478](/issue/70478).

The compiler now generates simpler names for function literals
(closures).
Previously, when the containing function is inlined, the function
literal's name can get quite long.
Now the compiler chooses the same name for the function literal
regardless of inlining.
It may also combine multiple instances of the same function literal
(as its containing function is inlined) to share the same code in
the compiled binary.
This change does not affect the functionality of Go code.
Tests that check symbol names may need update, although it is
recommended to not depend on the names of function literals.
For programs that [incorrectly](/pkg/reflect#Value.Pointer) compare
function code pointer for equality, the issue may be more exposed
with Go 1.27, as function literals with different captured closure
data may have equal code pointers in more cases.

---
Source: The Go project, https://go.dev/doc/go1.27. Licence: BSD 3-Clause, text CC BY 4.0.
