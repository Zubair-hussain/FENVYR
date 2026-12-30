# Introduction to Go 1.18: Compiler

Go 1.17 [implemented](go1.17#compiler) a new way of passing
function arguments and results using registers instead of the stack
on 64-bit x86 architecture on selected operating systems.
Go 1.18 expands the supported platforms to include 64-bit ARM (`GOARCH=arm64`),
big- and little-endian 64-bit PowerPC (`GOARCH=ppc64`, `ppc64le`),
as well as 64-bit x86 architecture (`GOARCH=amd64`)
on all operating systems.
On 64-bit ARM and 64-bit PowerPC systems, benchmarking shows
typical performance improvements of 10% or more.

As [mentioned](go1.17#compiler) in the Go 1.17 release notes,
this change does not affect the functionality of any safe Go code and
is designed to have no impact on most assembly code. See the
[Go 1.17 release notes](go1.17#compiler) for more details.

The compiler now can inline functions that contain range loops or
labeled for loops.

The new `-asan` compiler option supports the
new `go` command `-asan` option.

Because the compiler's type checker was replaced in its entirety to
support generics, some error messages now may use different wording
than before. In some cases, pre-Go 1.18 error messages provided more
detail or were phrased in a more helpful way.
We intend to address these cases in Go 1.19.

Because of changes in the compiler related to supporting generics, the
Go 1.18 compile speed can be roughly 15% slower than the Go 1.17 compile speed.
The execution time of the compiled code is not affected. We
intend to improve the speed of the compiler in future releases.

---
Source: The Go project, https://go.dev/doc/go1.18. Licence: BSD 3-Clause, text CC BY 4.0.
