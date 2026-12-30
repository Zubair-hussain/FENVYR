# Introduction to Go 1.2: Changes to the implementations and tools

### Pre-emption in the scheduler

In prior releases, a goroutine that was looping forever could starve out other
goroutines on the same thread, a serious problem when GOMAXPROCS
provided only one user thread.
In Go 1.2, this is partially addressed: The scheduler is invoked occasionally
upon entry to a function.
This means that any loop that includes a (non-inlined) function call can
be pre-empted, allowing other goroutines to run on the same thread.

### Limit on the number of threads

Go 1.2 introduces a configurable limit (default 10,000) to the total number of threads
a single program may have in its address space, to avoid resource starvation
issues in some environments.
Note that goroutines are multiplexed onto threads so this limit does not directly
limit the number of goroutines, only the number that may be simultaneously blocked
in a system call.
In practice, the limit is hard to reach.

The new [`SetMaxThreads`](/pkg/runtime/debug/#SetMaxThreads) function in the
[`runtime/debug`](/pkg/runtime/debug/) package controls the thread count limit.

_Updating_:
Few functions will be affected by the limit, but if a program dies because it hits the
limit, it could be modified to call `SetMaxThreads` to set a higher count.
Even better would be to refactor the program to need fewer threads, reducing consumption
of kernel resources.

### Stack size

In Go 1.2, the minimum size of the stack when a goroutine is created has been lifted from 4KB to 8KB.
Many programs were suffering performance problems with the old size, which had a tendency
to introduce expensive stack-segment switching in performance-critical sections.
The new number was determined by empirical testing.

At the other end, the new function [`SetMaxStack`](/pkg/runtime/debug/#SetMaxStack)
in the [`runtime/debug`](/pkg/runtime/debug) package controls
the _maximum_ size of a single goroutine's stack.
The default is 1GB on 64-bit systems and 250MB on 32-bit systems.
Before Go 1.2, it was too easy for a runaway recursion to consume all the memory on a machine.

_Updating_:
The increased minimum stack size may cause programs with many goroutines to use
more memory. There is no workaround, but plans for future releases
include new stack management technology that should address the problem better.

### Cgo and C++

The [`cgo`](/cmd/cgo/) command will now invoke the C++
compiler to build any pieces of the linked-to library that are written in C++;
[the documentation](/cmd/cgo/) has more detail.

### Godoc and vet moved to the go.tools subrepository

Both binaries are still included with the distribution, but the source code for the
godoc and vet commands has moved to the
[go.tools](https://code.google.com/p/go.tools) subrepository.

Also, the core of the godoc program has been split into a
[library](https://code.google.com/p/go/source/browse/?repo=tools#hg%2Fgodoc),
while the command itself is in a separate
[directory](https://code.google.com/p/go/source/browse/?repo=tools#hg%2Fcmd%2Fgodoc).
The move allows the code to be updated easily and the separation into a library and command
makes it easier to construct custom binaries for local sites and different deployment methods.

_Updating_:
Since godoc and vet are not part of the library,
no client Go code depends on their source and no updating is required.

The binary distributions available from [golang.org](/)
include these binaries, so users of these distributions are unaffected.

When building from source, users must use "go get" to install godoc and vet.
(The binaries will continue to be installed in their usual locations, not
`$GOPATH/bin`.)

	$ go get code.google.com/p/go.tools/cmd/godoc
	$ go get code.google.com/p/go.tools/cmd/vet

### Status of gccgo

We expect the future GCC 4.9 release to include gccgo with full
support for Go 1.2.
In the current (4.8.2) release of GCC, gccgo implements Go 1.1.2.

### Changes to the gc compiler and linker

Go 1.2 has several semantic changes to the workings of the gc compiler suite.
Most users will be unaffected by them.

The [`cgo`](/cmd/cgo/) command now
works when C++ is included in the library being linked against.
See the [`cgo`](/cmd/cgo/) documentation
for details.

The gc compiler displayed a vestigial detail of its origins when
a program had no `package` clause: it assumed
the file was in package `main`.
The past has been erased, and a missing `package` clause
is now an error.

On the ARM, the toolchain supports "external linking", which
is a step towards being able to build shared libraries with the gc
toolchain and to provide dynamic linking support for environments
in which that is necessary.

In the runtime for the ARM, with `5a`, it used to be possible to refer
to the runtime-internal `m` (machine) and `g`
(goroutine) variables using `R9` and `R10` directly.
It is now necessary to refer to them by their proper names.

Also on the ARM, the `5l` linker (sic) now defines the
`MOVBS` and `MOVHS` instructions
as synonyms of `MOVB` and `MOVH`,
to make clearer the separation between signed and unsigned
sub-word moves; the unsigned versions already existed with a
`U` suffix.

### Test coverage

One major new feature of [`go test`](/pkg/go/) is
that it can now compute and, with help from a new, separately installed
"go tool cover" program, display test coverage results.

The cover tool is part of the
[`go.tools`](https://code.google.com/p/go/source/checkout?repo=tools)
subrepository.
It can be installed by running

	$ go get code.google.com/p/go.tools/cmd/cover

The cover tool does two things.
First, when "go test" is given the `-cover` flag, it is run automatically
to rewrite the source for the package and insert instrumentation statements.
The test is then compiled and run as usual, and basic coverage statistics are reported:

	$ go test -cover fmt
	ok  	fmt	0.060s	coverage: 91.4% of statements
	$

Second, for more detailed reports, different flags to "go test" can create a coverage profile file,
which the cover program, invoked with "go tool cover", can then analyze.

Details on how to generate and analyze coverage statistics can be found by running the commands

	$ go help testflag
	$ go tool cover -help

### The go doc command is deleted

The "go doc" command is deleted.
Note that the [`godoc`](/cmd/godoc/) tool itself is not deleted,
just the wrapping of it by the [`go`](/cmd/go/) command.
All it did was show the documents for a package by package path,
which godoc itself already does with more flexibility.
It has therefore been deleted to reduce the number of documentation tools and,
as part of the restructuring of godoc, encourage better options in future.

_Updating_: For those who still need the precise functionality of running

	$ go doc

in a directory, the behavior is identical to running

	$ godoc .

### Changes to the go command

The [`go get`](/cmd/go/) command
now has a `-t` flag that causes it to download the dependencies
of the tests run by the package, not just those of the package itself.
By default, as before, dependencies of the tests are not downloaded.

---
Source: The Go project, https://go.dev/doc/go1.2. Licence: BSD 3-Clause, text CC BY 4.0.
