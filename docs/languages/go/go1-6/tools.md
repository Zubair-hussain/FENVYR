# Introduction to Go 1.6: Tools

### Cgo

There is one major change to [`cgo`](/cmd/cgo/), along with one minor change.

The major change is the definition of rules for sharing Go pointers with C code,
to ensure that such C code can coexist with Go's garbage collector.
Briefly, Go and C may share memory allocated by Go
when a pointer to that memory is passed to C as part of a `cgo` call,
provided that the memory itself contains no pointers to Go-allocated memory,
and provided that C does not retain the pointer after the call returns.
These rules are checked by the runtime during program execution:
if the runtime detects a violation, it prints a diagnosis and crashes the program.
The checks can be disabled by setting the environment variable
`GODEBUG=cgocheck=0`, but note that the vast majority of
code identified by the checks is subtly incompatible with garbage collection
in one way or another.
Disabling the checks will typically only lead to more mysterious failure modes.
Fixing the code in question should be strongly preferred
over turning off the checks.
See the [`cgo` documentation](/cmd/cgo/#hdr-Passing_pointers) for more details.

The minor change is
the addition of explicit `C.complexfloat` and `C.complexdouble` types,
separate from Go's `complex64` and `complex128`.
Matching the other numeric types, C's complex types and Go's complex type are
no longer interchangeable.

### Compiler Toolchain

The compiler toolchain is mostly unchanged.
Internally, the most significant change is that the parser is now hand-written
instead of generated from [yacc](/cmd/yacc/).

The compiler, linker, and `go` command have a new flag `-msan`,
analogous to `-race` and only available on linux/amd64,
that enables interoperation with the [Clang MemorySanitizer](https://clang.llvm.org/docs/MemorySanitizer.html).
Such interoperation is useful mainly for testing a program containing suspect C or C++ code.

The linker has a new option `-libgcc` to set the expected location
of the C compiler support library when linking [`cgo`](/cmd/cgo/) code.
The option is only consulted when using `-linkmode=internal`,
and it may be set to `none` to disable the use of a support library.

The implementation of [build modes started in Go 1.5](/doc/go1.5#link) has been expanded to more systems.
This release adds support for the `c-shared` mode on `android/386`, `android/amd64`,
`android/arm64`, `linux/386`, and `linux/arm64`;
for the `shared` mode on `linux/386`, `linux/arm`, `linux/amd64`, and `linux/ppc64le`;
and for the new `pie` mode (generating position-independent executables) on
`android/386`, `android/amd64`, `android/arm`, `android/arm64`, `linux/386`,
`linux/amd64`, `linux/arm`, `linux/arm64`, and `linux/ppc64le`.
See the [design document](/s/execmodes) for details.

As a reminder, the linker's `-X` flag changed in Go 1.5.
In Go 1.4 and earlier, it took two arguments, as in

	-X importpath.name value

Go 1.5 added an alternative syntax using a single argument
that is itself a `name=value` pair:

	-X importpath.name=value

In Go 1.5 the old syntax was still accepted, after printing a warning
suggesting use of the new syntax instead.
Go 1.6 continues to accept the old syntax and print the warning.
Go 1.7 will remove support for the old syntax.

### Gccgo

The release schedules for the GCC and Go projects do not coincide.
GCC release 5 contains the Go 1.4 version of gccgo.
The next release, GCC 6, will have the Go 1.6.1 version of gccgo.

### Go command

The [`go`](/cmd/go) command's basic operation
is unchanged, but there are a number of changes worth noting.

Go 1.5 introduced experimental support for vendoring,
enabled by setting the `GO15VENDOREXPERIMENT` environment variable to `1`.
Go 1.6 keeps the vendoring support, no longer considered experimental,
and enables it by default.
It can be disabled explicitly by setting
the `GO15VENDOREXPERIMENT` environment variable to `0`.
Go 1.7 will remove support for the environment variable.

The most likely problem caused by enabling vendoring by default happens
in source trees containing an existing directory named `vendor` that
does not expect to be interpreted according to new vendoring semantics.
In this case, the simplest fix is to rename the directory to anything other
than `vendor` and update any affected import paths.

For details about vendoring,
see the documentation for the [`go` command](/cmd/go/#hdr-Vendor_Directories)
and the [design document](/s/go15vendor).

There is a new build flag, `-msan`,
that compiles Go with support for the LLVM memory sanitizer.
This is intended mainly for use when linking against C or C++ code
that is being checked with the memory sanitizer.

### Go doc command

Go 1.5 introduced the
[`go doc`](/cmd/go/#hdr-Show_documentation_for_package_or_symbol) command,
which allows references to packages using only the package name, as in
`go` `doc` `http`.
In the event of ambiguity, the Go 1.5 behavior was to use the package
with the lexicographically earliest import path.
In Go 1.6, ambiguity is resolved by preferring import paths with
fewer elements, breaking ties using lexicographic comparison.
An important effect of this change is that original copies of packages
are now preferred over vendored copies.
Successful searches also tend to run faster.

### Go vet command

The [`go vet`](/cmd/vet) command now diagnoses
passing function or method values as arguments to `Printf`,
such as when passing `f` where `f()` was intended.

---
Source: The Go project, https://go.dev/doc/go1.6. Licence: BSD 3-Clause, text CC BY 4.0.
