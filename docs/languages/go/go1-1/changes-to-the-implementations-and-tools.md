# Introduction to Go 1.1: Changes to the implementations and tools

### Status of gccgo

The GCC release schedule does not coincide with the Go release schedule, so some skew is inevitable in
`gccgo`'s releases.
The 4.8.0 version of GCC shipped in March, 2013 and includes a nearly-Go 1.1 version of `gccgo`.
Its library is a little behind the release, but the biggest difference is that method values are not implemented.
Sometime around July 2013, we expect 4.8.2 of GCC to ship with a `gccgo`
providing a complete Go 1.1 implementation.

### Command-line flag parsing

In the gc toolchain, the compilers and linkers now use the
same command-line flag parsing rules as the Go flag package, a departure
from the traditional Unix flag parsing. This may affect scripts that invoke
the tool directly.
For example,
`go tool 6c -Fw -Dfoo` must now be written
`go tool 6c -F -w -D foo`.

### Size of int on 64-bit platforms

The language allows the implementation to choose whether the `int` type and
`uint` types are 32 or 64 bits. Previous Go implementations made `int`
and `uint` 32 bits on all systems. Both the gc and gccgo implementations
now make
`int` and `uint` 64 bits on 64-bit platforms such as AMD64/x86-64.
Among other things, this enables the allocation of slices with
more than 2 billion elements on 64-bit platforms.

_Updating_:
Most programs will be unaffected by this change.
Because Go does not allow implicit conversions between distinct
[numeric types](/ref/spec#Numeric_types),
no programs will stop compiling due to this change.
However, programs that contain implicit assumptions
that `int` is only 32 bits may change behavior.
For example, this code prints a positive number on 64-bit systems and
a negative one on 32-bit systems:

	x := ^uint32(0) // x is 0xffffffff
	i := int(x)     // i is -1 on 32-bit systems, 0xffffffff on 64-bit
	fmt.Println(i)

Portable code intending 32-bit sign extension (yielding `-1` on all systems)
would instead say:

	i := int(int32(x))

### Heap size on 64-bit architectures

On 64-bit architectures, the maximum heap size has been enlarged substantially,
from a few gigabytes to several tens of gigabytes.
(The exact details depend on the system and may change.)

On 32-bit architectures, the heap size has not changed.

_Updating_:
This change should have no effect on existing programs beyond allowing them
to run with larger heaps.

### Unicode

To make it possible to represent code points greater than 65535 in UTF-16,
Unicode defines _surrogate halves_,
a range of code points to be used only in the assembly of large values, and only in UTF-16.
The code points in that surrogate range are illegal for any other purpose.
In Go 1.1, this constraint is honored by the compiler, libraries, and run-time:
a surrogate half is illegal as a rune value, when encoded as UTF-8, or when
encoded in isolation as UTF-16.
When encountered, for example in converting from a rune to UTF-8, it is
treated as an encoding error and will yield the replacement rune,
[`utf8.RuneError`](/pkg/unicode/utf8/#RuneError),
U+FFFD.

This program,

	import "fmt"

	func main() {
	    fmt.Printf("%+q\n", string(0xD800))
	}

printed `"\ud800"` in Go 1.0, but prints `"\ufffd"` in Go 1.1.

Surrogate-half Unicode values are now illegal in rune and string constants, so constants such as
`'\ud800'` and `"\ud800"` are now rejected by the compilers.
When written explicitly as UTF-8 encoded bytes,
such strings can still be created, as in `"\xed\xa0\x80"`.
However, when such a string is decoded as a sequence of runes, as in a range loop, it will yield only `utf8.RuneError`
values.

The Unicode byte order mark U+FEFF, encoded in UTF-8, is now permitted as the first
character of a Go source file.
Even though its appearance in the byte-order-free UTF-8 encoding is clearly unnecessary,
some editors add the mark as a kind of "magic number" identifying a UTF-8 encoded file.

_Updating_:
Most programs will be unaffected by the surrogate change.
Programs that depend on the old behavior should be modified to avoid the issue.
The byte-order-mark change is strictly backward-compatible.

### Race detector

A major addition to the tools is a _race detector_, a way to
find bugs in programs caused by concurrent access of the same
variable, where at least one of the accesses is a write.
This new facility is built into the `go` tool.
For now, it is only available on Linux, Mac OS X, and Windows systems with
64-bit x86 processors.
To enable it, set the `-race` flag when building or testing your program
(for instance, `go test -race`).
The race detector is documented in [a separate article](/doc/articles/race_detector.html).

### The gc assemblers

Due to the change of the [`int`](#int) to 64 bits and
a new internal [representation of functions](/s/go11func),
the arrangement of function arguments on the stack has changed in the gc toolchain.
Functions written in assembly will need to be revised at least
to adjust frame pointer offsets.

_Updating_:
The `go vet` command now checks that functions implemented in assembly
match the Go function prototypes they implement.

### Changes to the go command

The [`go`](/cmd/go/) command has acquired several
changes intended to improve the experience for new Go users.

First, when compiling, testing, or running Go code, the `go` command will now give more detailed error messages,
including a list of paths searched, when a package cannot be located.

	$ go build foo/quxx
	can't load package: package foo/quxx: cannot find package "foo/quxx" in any of:
	        /home/you/go/src/pkg/foo/quxx (from $GOROOT)
	        /home/you/src/foo/quxx (from $GOPATH)

Second, the `go get` command no longer allows `$GOROOT`
as the default destination when downloading package source.
To use the `go get`
command, a [valid `$GOPATH`](/doc/code.html#GOPATH) is now required.

	$ GOPATH= go get code.google.com/p/foo/quxx
	package code.google.com/p/foo/quxx: cannot download, $GOPATH not set. For more details see: go help gopath

Finally, as a result of the previous change, the `go get` command will also fail
when `$GOPATH` and `$GOROOT` are set to the same value.

	$ GOPATH=$GOROOT go get code.google.com/p/foo/quxx
	warning: GOPATH set to GOROOT (/home/you/go) has no effect
	package code.google.com/p/foo/quxx: cannot download, $GOPATH must not be set to $GOROOT. For more details see: go help gopath

### Changes to the go test command

The [`go test`](/cmd/go/#hdr-Test_packages)
command no longer deletes the binary when run with profiling enabled,
to make it easier to analyze the profile.
The implementation sets the `-c` flag automatically, so after running,

	$ go test -cpuprofile cpuprof.out mypackage

the file `mypackage.test` will be left in the directory where `go test` was run.

The [`go test`](/cmd/go/#hdr-Test_packages)
command can now generate profiling information
that reports where goroutines are blocked, that is,
where they tend to stall waiting for an event such as a channel communication.
The information is presented as a
_blocking profile_
enabled with the
`-blockprofile`
option of
`go test`.
Run `go help test` for more information.

### Changes to the go fix command

The [`fix`](/cmd/fix/) command, usually run as
`go fix`, no longer applies fixes to update code from
before Go 1 to use Go 1 APIs.
To update pre-Go 1 code to Go 1.1, use a Go 1.0 toolchain
to convert the code to Go 1.0 first.

### Build constraints

The "`go1.1`" tag has been added to the list of default
[build constraints](/pkg/go/build/#hdr-Build_Constraints).
This permits packages to take advantage of the new features in Go 1.1 while
remaining compatible with earlier versions of Go.

To build a file only with Go 1.1 and above, add this build constraint:

	// +build go1.1

To build a file only with Go 1.0.x, use the converse constraint:

	// +build !go1.1

### Additional platforms

The Go 1.1 toolchain adds experimental support for `freebsd/arm`,
`netbsd/386`, `netbsd/amd64`, `netbsd/arm`,
`openbsd/386` and `openbsd/amd64` platforms.

An ARMv6 or later processor is required for `freebsd/arm` or
`netbsd/arm`.

Go 1.1 adds experimental support for `cgo` on `linux/arm`.

### Cross compilation

When cross-compiling, the `go` tool will disable `cgo`
support by default.

To explicitly enable `cgo`, set `CGO_ENABLED=1`.

---
Source: The Go project, https://go.dev/doc/go1.1. Licence: BSD 3-Clause, text CC BY 4.0.
