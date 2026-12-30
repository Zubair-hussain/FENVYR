# Introduction to Go 1.11: Tools

### Modules, package versioning, and dependency management

Go 1.11 adds preliminary support for a [new concept called “modules,”](/cmd/go/#hdr-Modules__module_versions__and_more)
an alternative to GOPATH with integrated support for versioning and
package distribution.
Using modules, developers are no longer confined to working inside GOPATH,
version dependency information is explicit yet lightweight,
and builds are more reliable and reproducible.

Module support is considered experimental.
Details are likely to change in response to feedback from Go 1.11 users,
and we have more tools planned.
Although the details of module support may change, projects that convert
to modules using Go 1.11 will continue to work with Go 1.12 and later.
If you encounter bugs using modules,
please [file issues](/issue/new)
so we can fix them. For more information, see the
[`go` command documentation](/cmd/go#hdr-Modules__module_versions__and_more).

### Import path restriction

Because Go module support assigns special meaning to the
`@` symbol in command line operations,
the `go` command now disallows the use of
import paths containing `@` symbols.
Such import paths were never allowed by `go` `get`,
so this restriction can only affect users building
custom GOPATH trees by other means.

### Package loading

The new package
[`golang.org/x/tools/go/packages`](https://godoc.org/golang.org/x/tools/go/packages)
provides a simple API for locating and loading packages of Go source code.
Although not yet part of the standard library, for many tasks it
effectively replaces the [`go/build`](/pkg/go/build)
package, whose API is unable to fully support modules.
Because it runs an external query command such as
[`go list`](/cmd/go/#hdr-List_packages)
to obtain information about Go packages, it enables the construction of
analysis tools that work equally well with alternative build systems
such as [Bazel](https://bazel.build)
and [Buck](https://buckbuild.com).

### Build cache requirement

Go 1.11 will be the last release to support setting the environment
variable `GOCACHE=off` to disable the
[build cache](/cmd/go/#hdr-Build_and_test_caching),
introduced in Go 1.10.
Starting in Go 1.12, the build cache will be required,
as a step toward eliminating `$GOPATH/pkg`.
The module and package loading support described above
already require that the build cache be enabled.
If you have disabled the build cache to avoid problems you encountered,
please [file an issue](/issue/new) to let us know about them.

### Compiler toolchain

More functions are now eligible for inlining by default, including
functions that call `panic`.

The compiler toolchain now supports column information
in [line
directives](/cmd/compile/#hdr-Compiler_Directives).

A new package export data format has been introduced.
This should be transparent to end users, except for speeding up
build times for large Go projects.
If it does cause problems, it can be turned off again by
passing `-gcflags=all=-iexport=false` to
the `go` tool when building a binary.

The compiler now rejects unused variables declared in a type switch
guard, such as `x` in the following example:

	func f(v interface{}) {
		switch x := v.(type) {
		}
	}

This was already rejected by both `gccgo`
and [go/types](/pkg/go/types/).

### Assembler

The assembler for `amd64` now accepts AVX512 instructions.

### Debugging

The compiler now produces significantly more accurate debug
information for optimized binaries, including variable location
information, line numbers, and breakpoint locations.
This should make it possible to debug binaries
compiled _without_ `-N` `-l`.
There are still limitations to the quality of the debug information,
some of which are fundamental, and some of which will continue to
improve with future releases.

DWARF sections are now compressed by default because of the expanded
and more accurate debug information produced by the compiler.
This is transparent to most ELF tools (such as debuggers on Linux
and \*BSD) and is supported by the Delve debugger on all platforms,
but has limited support in the native tools on macOS and Windows.
To disable DWARF compression,
pass `-ldflags=-compressdwarf=false` to
the `go` tool when building a binary.

Go 1.11 adds experimental support for calling Go functions from
within a debugger.
This is useful, for example, to call `String` methods
when paused at a breakpoint.
This is currently only supported by Delve (version 1.1.0 and up).

### Test

Since Go 1.10, the `go` `test` command runs
`go` `vet` on the package being tested,
to identify problems before running the test. Since `vet`
typechecks the code with [go/types](/pkg/go/types/)
before running, tests that do not typecheck will now fail.
In particular, tests that contain an unused variable inside a
closure compiled with Go 1.10, because the Go compiler incorrectly
accepted them ([Issue #3059](/issues/3059)),
but will now fail, since `go/types` correctly reports an
"unused variable" error in this case.

The `-memprofile` flag
to `go` `test` now defaults to the
"allocs" profile, which records the total bytes allocated since the
test began (including garbage-collected bytes).

### Vet

The [`go` `vet`](/cmd/vet/)
command now reports a fatal error when the package under analysis
does not typecheck. Previously, a type checking error simply caused
a warning to be printed, and `vet` to exit with status 1.

Additionally, [`go` `vet`](/cmd/vet)
has become more robust when format-checking `printf` wrappers.
Vet now detects the mistake in this example:

	func wrapper(s string, args ...interface{}) {
		fmt.Printf(s, args...)
	}

	func main() {
		wrapper("%s", 42)
	}

### Trace

With the new `runtime/trace`
package's [user
annotation API](/pkg/runtime/trace/#hdr-User_annotation), users can record application-level information
in execution traces and create groups of related goroutines.
The `go` `tool` `trace`
command visualizes this information in the trace view and the new
user task/region analysis page.

### Cgo

Since Go 1.10, cgo has translated some C pointer types to the Go
type `uintptr`. These types include
the `CFTypeRef` hierarchy in Darwin's CoreFoundation
framework and the `jobject` hierarchy in Java's JNI
interface. In Go 1.11, several improvements have been made to the code
that detects these types. Code that uses these types may need some
updating. See the [Go 1.10 release notes](go1.10.html#cgo) for
details.

### Go command

The environment variable `GOFLAGS` may now be used
to set default flags for the `go` command.
This is useful in certain situations.
Linking can be noticeably slower on underpowered systems due to DWARF,
and users may want to set `-ldflags=-w` by default.
For modules, some users and CI systems will want vendoring always,
so they should set `-mod=vendor` by default.
For more information, see the [`go`
command documentation](/cmd/go/#hdr-Environment_variables).

### Godoc

Go 1.11 will be the last release to support `godoc`'s command-line interface.
In future releases, `godoc` will only be a web server. Users should use
`go` `doc` for command-line help output instead.

The `godoc` web server now shows which version of Go introduced
new API features. The initial Go version of types, funcs, and methods are shown
right-aligned. For example, see [`UserCacheDir`](/pkg/os/#UserCacheDir), with "1.11"
on the right side. For struct fields, inline comments are added when the struct field was
added in a Go version other than when the type itself was introduced.
For a struct field example, see
[`ClientTrace.Got1xxResponse`](/pkg/net/http/httptrace/#ClientTrace.Got1xxResponse).

### Gofmt

One minor detail of the default formatting of Go source code has changed.
When formatting expression lists with inline comments, the comments were
aligned according to a heuristic.
However, in some cases the alignment would be split up too easily, or
introduce too much whitespace.
The heuristic has been changed to behave better for human-written code.

Note that these kinds of minor updates to gofmt are expected from time to
time.
In general, systems that need consistent formatting of Go source code should
use a specific version of the `gofmt` binary.
See the [go/format](/pkg/go/format/) package documentation for more
information.

### Run

The [`go` `run`](/cmd/go/)
command now allows a single import path, a directory name or a
pattern matching a single package.
This allows `go` `run` `pkg` or `go` `run` `dir`, most importantly `go` `run` `.`

---
Source: The Go project, https://go.dev/doc/go1.11. Licence: BSD 3-Clause, text CC BY 4.0.
